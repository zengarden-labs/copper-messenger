//! The sharer's ink overlay on Wayland: a click-through layer-shell surface of our own
//! over the shared output (GPUI has none). See [`crate::ink`] for the drawing itself.

use std::fs::File;
use std::os::fd::AsFd;
use std::os::unix::fs::FileExt;

use anyhow::{Context, Result};
use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::wl_buffer::{self, WlBuffer};
use wayland_client::protocol::wl_compositor::WlCompositor;
use wayland_client::protocol::wl_output::{self, WlOutput};
use wayland_client::protocol::wl_pointer::{self, WlPointer};
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::protocol::wl_region::WlRegion;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_shm::{self, WlShm};
use wayland_client::protocol::wl_shm_pool::WlShmPool;
use wayland_client::protocol::wl_surface::WlSurface;
use wayland_client::{delegate_noop, Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1};
use wayland_protocols_wlr::layer_shell::v1::client::zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1};

use crate::ink::{extent, render, Canvas, Ink, Local, OnLocal, Pixels, Place, Rect, Tool};

/// The sharer's strokes are numbered from here, apart from the viewers'.
const LOCAL_IDS: u32 = 1 << 30;
const BTN_LEFT: u32 = 0x110;
const BTN_RIGHT: u32 = 0x111;

enum Cmd {
    Draw(Canvas, Place),
    Tool(Tool),
    /// Everything goes, the sharer's strokes too.
    Clear,
    Stop,
}

/// The sharer's overlay on one output. Dropping it removes it.
pub struct Overlay {
    tx: calloop::channel::Sender<Cmd>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Overlay {
    pub fn start(output: &str, on_local: OnLocal) -> Result<Overlay> {
        let (tx, rx) = calloop::channel::channel::<Cmd>();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel::<Result<()>>();
        let output = output.to_owned();
        let thread = std::thread::Builder::new().name("copper-ink".into()).spawn(move || {
            if let Err(e) = run(&output, rx, &ready_tx, on_local) {
                tracing::warn!(error = %format!("{e:#}"), "ink overlay ended");
                let _ = ready_tx.send(Err(e));
            }
        })?;
        ready_rx.recv().context("the overlay thread stopped")??;
        Ok(Overlay { tx, thread: Some(thread) })
    }

    /// Show `canvas` with the shared picture at `place` (fractions of the output).
    pub fn draw(&self, canvas: &Canvas, place: Place) {
        let _ = self.tx.send(Cmd::Draw(canvas.clone(), place));
    }

    /// Wipe what the sharer drew (the hub's canvas comes with `draw`).
    pub fn clear(&self) {
        let _ = self.tx.send(Cmd::Clear);
    }

    /// Give the sharer a tool on the overlay, or take it away.
    pub fn tool(&self, tool: Tool) {
        let _ = self.tx.send(Cmd::Tool(tool));
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Stop);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct State {
    outputs: hypr_wl::Outputs,
    surface: Option<WlSurface>,
    layer: Option<ZwlrLayerSurfaceV1>,
    shm: WlShm,
    qh: QueueHandle<State>,
    file: Option<File>,
    buffer: Option<WlBuffer>,
    pixels: Option<Pixels>,
    busy: bool,
    /// What to show, and the area to redraw once the buffer is free.
    want: (Canvas, Place),
    shown: (Canvas, Place),
    dirty: Option<Rect>,
    /// The last place asked for, as fractions (for a new buffer size).
    frac: Place,
    stopped: bool,
    compositor: WlCompositor,
    /// What the viewers drew (the hub's canvas), and what the sharer draws here.
    remote: Canvas,
    local: Canvas,
    tool: Tool,
    pointer_at: Option<(f32, f32)>,
    stroke: Option<u32>,
    next_stroke: u32,
    on_local: OnLocal,
}

impl State {
    /// Both drawings as one picture.
    fn merged(&self) -> Canvas {
        let mut c = self.remote.clone();
        c.strokes.extend(self.local.strokes.iter().cloned());
        if self.local.laser.is_some() {
            c.laser = self.local.laser;
        }
        c
    }

    fn redraw(&mut self) {
        let (c, f) = (self.merged(), self.frac);
        self.update(c, f);
    }

    /// Draw here and tell the viewers.
    fn emit(&mut self, ink: Ink) {
        self.local.apply(&ink);
        (self.on_local)(Local::Ink(ink));
        self.redraw();
    }

    /// The pointer as a fraction of the shared picture; `None` outside it.
    fn fraction(&self, clamp: bool) -> Option<(f32, f32)> {
        let (x, y) = self.pointer_at?;
        let p = self.pixels.as_ref()?;
        let (px, py, pw, ph) = (self.frac.0 * p.w as f32, self.frac.1 * p.h as f32, self.frac.2 * p.w as f32, self.frac.3 * p.h as f32);
        if pw < 1. || ph < 1. {
            return None;
        }
        let (fx, fy) = ((x - px) / pw, (y - py) / ph);
        if clamp {
            return Some((fx.clamp(0., 1.), fy.clamp(0., 1.)));
        }
        ((0. ..=1.).contains(&fx) && (0. ..=1.).contains(&fy)).then_some((fx, fy))
    }

    /// With a tool the overlay takes the pointer over the whole output; without, an
    /// empty input region lets clicks through.
    fn set_tool(&mut self, tool: Tool) {
        if self.tool == Tool::Laser && tool != Tool::Laser && self.local.laser.is_some() {
            self.emit(Ink::LaserOff);
        }
        self.tool = tool;
        self.stroke = None;
        let Some(surface) = &self.surface else { return };
        let region: WlRegion = self.compositor.create_region(&self.qh, ());
        if tool != Tool::Off {
            region.add(0, 0, i32::MAX, i32::MAX);
        }
        surface.set_input_region(Some(&region));
        region.destroy();
        surface.commit();
    }

    fn pointer_moved(&mut self) {
        match self.tool {
            Tool::Laser => match self.fraction(false) {
                Some((x, y)) => self.emit(Ink::Laser { x, y }),
                None if self.local.laser.is_some() => self.emit(Ink::LaserOff),
                None => {}
            },
            Tool::Pen(color) => {
                if let (Some(id), Some(at)) = (self.stroke, self.fraction(true)) {
                    self.emit(Ink::Stroke { id, color, width: 5., pts: vec![at] });
                }
            }
            Tool::Off => {}
        }
    }

    fn button(&mut self, button: u32, pressed: bool) {
        if button == BTN_RIGHT && pressed {
            self.set_tool(Tool::Off);
            (self.on_local)(Local::ToolOff);
            return;
        }
        if button != BTN_LEFT {
            return;
        }
        match (self.tool, pressed) {
            (Tool::Pen(color), true) => {
                if let Some(at) = self.fraction(false) {
                    let id = LOCAL_IDS + self.next_stroke;
                    self.next_stroke += 1;
                    self.stroke = Some(id);
                    self.emit(Ink::Stroke { id, color, width: 5., pts: vec![at] });
                }
            }
            (_, false) => self.stroke = None,
            _ => {}
        }
    }

    /// Mark what changed between what is shown and what is wanted, and redraw it.
    fn update(&mut self, canvas: Canvas, place: Place) {
        // From fractions of the output to the overlay's pixels.
        let place = match &self.pixels {
            Some(p) => (place.0 * p.w as f32, place.1 * p.h as f32, place.2 * p.w as f32, place.3 * p.h as f32),
            None => place,
        };
        self.update_px(canvas, place);
    }

    fn update_px(&mut self, canvas: Canvas, place: Place) {
        let Some(p) = &self.pixels else {
            self.want = (canvas, place);
            return;
        };
        let (w, h) = (p.w, p.h);
        let old = extent(&self.shown.0, self.shown.1, w, h);
        let new = extent(&canvas, place, w, h);
        let changed = match (old, new) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (a, b) => a.or(b),
        };
        if let Some(c) = changed {
            self.dirty = Some(self.dirty.map_or(c, |d| d.union(c)));
        }
        self.want = (canvas, place);
        self.flush();
    }

    fn flush(&mut self) {
        if self.busy {
            return;
        }
        let (Some(dirty), Some(p), Some(file), Some(buffer), Some(surface)) = (self.dirty.take(), self.pixels.as_mut(), &self.file, &self.buffer, &self.surface) else { return };
        render(p, &self.want.0, self.want.1, dirty);
        let stride = p.w * 4;
        for y in dirty.y0..dirty.y1 {
            let row = &p.px[y * p.w + dirty.x0..y * p.w + dirty.x1];
            let bytes: Vec<u8> = row.iter().flat_map(|v| v.to_le_bytes()).collect();
            let _ = file.write_at(&bytes, (y * stride + dirty.x0 * 4) as u64);
        }
        surface.attach(Some(buffer), 0, 0);
        surface.damage_buffer(dirty.x0 as i32, dirty.y0 as i32, (dirty.x1 - dirty.x0) as i32, (dirty.y1 - dirty.y0) as i32);
        surface.commit();
        self.busy = true;
        self.shown = self.want.clone();
    }

    fn allocate(&mut self, w: usize, h: usize) -> Result<()> {
        let dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let path = dir.join(format!("copper-ink-{}-{}", std::process::id(), w * h));
        let file = File::options().read(true).write(true).create(true).truncate(true).open(&path)?;
        let _ = std::fs::remove_file(&path);
        let size = w * h * 4;
        file.set_len(size as u64)?;
        let pool: WlShmPool = self.shm.create_pool(file.as_fd(), size as i32, &self.qh, ());
        let buffer = pool.create_buffer(0, w as i32, h as i32, (w * 4) as i32, wl_shm::Format::Argb8888, &self.qh, ());
        pool.destroy();
        if let Some(b) = self.buffer.take() {
            b.destroy();
        }
        self.file = Some(file);
        self.buffer = Some(buffer);
        self.pixels = Some(Pixels::new(w, h));
        self.busy = false;
        self.shown = (Canvas::default(), (0., 0., 0., 0.));
        self.dirty = Some(Rect { x0: 0, y0: 0, x1: w, y1: h });
        Ok(())
    }
}

impl hypr_wl::LoopState for State {
    type Cmd = Cmd;

    fn on_cmd(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Draw(c, place) => {
                self.frac = place;
                self.remote = c;
                self.redraw();
            }
            Cmd::Clear => {
                self.local = Canvas::default();
                self.stroke = None;
                self.redraw();
            }
            Cmd::Tool(tool) => self.set_tool(tool),
            Cmd::Stop => self.stopped = true,
        }
    }

    fn stop(&mut self) {
        self.stopped = true;
    }

    fn stop_requested(&self) -> bool {
        self.stopped
    }
}

fn run(output: &str, rx: calloop::channel::Channel<Cmd>, ready: &std::sync::mpsc::Sender<Result<()>>, on_local: OnLocal) -> Result<()> {
    let (conn, globals, mut queue) = hypr_wl::init::<State>(&hypr_wl::Target::default())?;
    let qh = queue.handle();
    let compositor: WlCompositor = globals.bind(&qh, 4..=6, ()).context("no wl_compositor")?;
    let shm: WlShm = globals.bind(&qh, 1..=1, ()).context("no wl_shm")?;
    let shell: ZwlrLayerShellV1 = globals.bind(&qh, 1..=4, ()).context("no layer shell")?;
    let outputs = hypr_wl::Outputs::bind(&globals, &qh)?;
    // The pointer, for the sharer's own drawing (none: the overlay only shows).
    if let Ok(seat) = globals.bind::<WlSeat, _, _>(&qh, 1..=5, ()) {
        seat.get_pointer(&qh, ());
    }
    let mut state = State {
        compositor: compositor.clone(),
        remote: Canvas::default(),
        local: Canvas::default(),
        tool: Tool::Off,
        pointer_at: None,
        stroke: None,
        next_stroke: 0,
        on_local,
        outputs,
        surface: None,
        layer: None,
        shm,
        qh: qh.clone(),
        file: None,
        buffer: None,
        pixels: None,
        busy: false,
        want: (Canvas::default(), (0., 0., 0., 0.)),
        shown: (Canvas::default(), (0., 0., 0., 0.)),
        dirty: None,
        frac: (0., 0., 1., 1.),
        stopped: false,
    };
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    let (wl_out, _) = state.outputs.find(output)?;
    let surface = compositor.create_surface(&qh, ());
    // An empty input region: clicks go through to the windows below.
    let region: WlRegion = compositor.create_region(&qh, ());
    surface.set_input_region(Some(&region));
    region.destroy();
    let layer = shell.get_layer_surface(&surface, Some(&wl_out), Layer::Overlay, "copper-ink".into(), &qh, ());
    layer.set_anchor(Anchor::Top | Anchor::Bottom | Anchor::Left | Anchor::Right);
    layer.set_exclusive_zone(-1);
    layer.set_keyboard_interactivity(KeyboardInteractivity::None);
    layer.set_size(0, 0);
    surface.commit();
    state.surface = Some(surface);
    state.layer = Some(layer);
    queue.roundtrip(&mut state)?;
    let _ = ready.send(Ok(()));
    hypr_wl::run_loop(conn, queue, rx, &mut state)?;
    if let Some(b) = state.buffer.take() {
        b.destroy();
    }
    if let Some(l) = state.layer.take() {
        l.destroy();
    }
    if let Some(s) = state.surface.take() {
        s.destroy();
    }
    Ok(())
}

impl Dispatch<ZwlrLayerSurfaceV1, ()> for State {
    fn event(s: &mut Self, l: &ZwlrLayerSurfaceV1, e: zwlr_layer_surface_v1::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            zwlr_layer_surface_v1::Event::Configure { serial, width, height } => {
                l.ack_configure(serial);
                let size = (width as usize, height as usize);
                if size.0 > 0 && size.1 > 0 && s.pixels.as_ref().is_none_or(|p| (p.w, p.h) != size) {
                    if let Err(e) = s.allocate(size.0, size.1) {
                        tracing::warn!(error = %e, "ink overlay buffer");
                        return;
                    }
                }
                s.redraw();
                if s.dirty.is_some() || s.shown.0.is_empty() {
                    s.dirty = Some(s.dirty.unwrap_or(Rect { x0: 0, y0: 0, x1: size.0, y1: size.1 }));
                    s.flush();
                }
            }
            zwlr_layer_surface_v1::Event::Closed => s.stopped = true,
            _ => {}
        }
    }
}

impl Dispatch<WlPointer, ()> for State {
    fn event(s: &mut Self, _: &WlPointer, e: wl_pointer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match e {
            wl_pointer::Event::Enter { surface_x, surface_y, .. } | wl_pointer::Event::Motion { surface_x, surface_y, .. } => {
                // Surface coordinates are logical; the buffer has the same size.
                s.pointer_at = Some((surface_x as f32, surface_y as f32));
                s.pointer_moved();
            }
            wl_pointer::Event::Leave { .. } => {
                s.pointer_at = None;
                s.stroke = None;
                s.pointer_moved();
            }
            wl_pointer::Event::Button { button, state, .. } => {
                s.button(button, matches!(state, wayland_client::WEnum::Value(wl_pointer::ButtonState::Pressed)));
            }
            _ => {}
        }
    }
}

impl Dispatch<WlBuffer, ()> for State {
    fn event(s: &mut Self, _: &WlBuffer, e: wl_buffer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_buffer::Event::Release = e {
            s.busy = false;
            s.flush();
        }
    }
}

impl Dispatch<WlOutput, ()> for State {
    fn event(s: &mut Self, o: &WlOutput, e: wl_output::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        s.outputs.handle(o, e);
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &WlRegistry, _: wayland_client::protocol::wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

delegate_noop!(State: ignore WlCompositor);
delegate_noop!(State: ignore WlShm);
delegate_noop!(State: ignore WlShmPool);
delegate_noop!(State: ignore WlSurface);
delegate_noop!(State: ignore WlRegion);
delegate_noop!(State: ignore WlSeat);
delegate_noop!(State: ignore ZwlrLayerShellV1);
