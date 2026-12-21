//! Drawing on a shared screen: the viewer's laser pointer and marker strokes, shown on
//! the viewer's stage and, on the sharer's side, in a click-through overlay over the
//! shared screen (a layer-shell surface of our own: GPUI has none). The sharer draws
//! there too: with a tool on, the overlay takes the pointer (a right click gives it
//! back) and what is drawn goes to the viewers.
//!
//! Positions are fractions of the shared picture (0..1), so they mean the same place on
//! both sides whatever the sizes. The messages travel as JSON lines over a second
//! connection through the share's tunnel (token, then `I` instead of a newline).
//!
//! This file is the portable side (the messages, the canvas and its pixels); the sharer's
//! overlay is each system's own ([`Overlay`], on Linux a Wayland layer surface).

use std::time::Instant;

use serde::{Deserialize, Serialize};

#[cfg(target_os = "linux")]
pub use crate::ink_wayland::Overlay;

/// One drawing message.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Ink {
    /// The viewer's pointer, as a laser dot.
    Laser { x: f32, y: f32 },
    LaserOff,
    /// Points added to stroke `id` (created by its first message); colour 0xRRGGBB, width
    /// in screen pixels.
    Stroke { id: u32, color: u32, width: f32, pts: Vec<(f32, f32)> },
    /// Everything drawn goes.
    Clear,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub id: u32,
    pub color: u32,
    pub width: f32,
    pub pts: Vec<(f32, f32)>,
}

/// What is drawn: the strokes, and the laser while it is on.
#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub laser: Option<(f32, f32, Instant)>,
    pub strokes: Vec<Stroke>,
}

impl Canvas {
    pub fn apply(&mut self, ink: &Ink) {
        match ink {
            Ink::Laser { x, y } => self.laser = Some((*x, *y, Instant::now())),
            Ink::LaserOff => self.laser = None,
            Ink::Stroke { id, color, width, pts } => match self.strokes.iter_mut().find(|s| s.id == *id) {
                Some(s) => s.pts.extend_from_slice(pts),
                None => self.strokes.push(Stroke { id: *id, color: *color, width: *width, pts: pts.clone() }),
            },
            Ink::Clear => {
                self.strokes.clear();
                self.laser = None;
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.laser.is_none() && self.strokes.is_empty()
    }
}

/// The overlay's pixels: premultiplied ARGB, `w` × `h`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // used by the overlay
pub(crate) struct Pixels {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) px: Vec<u32>,
}

impl Pixels {
    pub(crate) fn new(w: usize, h: usize) -> Self {
        Pixels { w, h, px: vec![0; w * h] }
    }

    pub(crate) fn clear(&mut self, r: Rect) {
        for y in r.y0..r.y1 {
            self.px[y * self.w + r.x0..y * self.w + r.x1].fill(0);
        }
    }

    /// A filled disc, clipped to `clip`.
    pub(crate) fn disc(&mut self, cx: f32, cy: f32, rad: f32, argb: u32, clip: Rect) {
        let x0 = ((cx - rad).floor().max(clip.x0 as f32)) as usize;
        let x1 = ((cx + rad).ceil().min(clip.x1 as f32)).max(0.) as usize;
        let y0 = ((cy - rad).floor().max(clip.y0 as f32)) as usize;
        let y1 = ((cy + rad).ceil().min(clip.y1 as f32)).max(0.) as usize;
        let r2 = rad * rad;
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= r2 {
                    let p = &mut self.px[y * self.w + x];
                    *p = over(argb, *p);
                }
            }
        }
    }

    pub(crate) fn segment(&mut self, a: (f32, f32), b: (f32, f32), rad: f32, argb: u32, clip: Rect) {
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let steps = (len / (rad * 0.5).max(0.5)).ceil().max(1.) as usize;
        for i in 0..=steps {
            let k = i as f32 / steps as f32;
            self.disc(a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k, rad, argb, clip);
        }
    }
}

/// `src` over `dst`, both premultiplied ARGB.
pub(crate) fn over(src: u32, dst: u32) -> u32 {
    let sa = src >> 24;
    if sa == 255 {
        return src;
    }
    let inv = 255 - sa;
    let ch = |s: u32, shift: u32| ((s >> shift) & 255) + (((dst >> shift) & 255) * inv + 127) / 255;
    (ch(src, 24) << 24) | (ch(src, 16) << 16) | (ch(src, 8) << 8) | ch(src, 0)
}

pub(crate) fn premul(rgb: u32, alpha: u32) -> u32 {
    let c = |shift: u32| (((rgb >> shift) & 255) * alpha + 127) / 255;
    (alpha << 24) | (c(16) << 16) | (c(8) << 8) | c(0)
}

/// A pixel rectangle, end-exclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub(crate) x0: usize,
    pub(crate) y0: usize,
    pub(crate) x1: usize,
    pub(crate) y1: usize,
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // used by the overlay
impl Rect {
    pub(crate) fn union(self, o: Rect) -> Rect {
        Rect { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }

    pub(crate) fn around(x: f32, y: f32, pad: f32, w: usize, h: usize) -> Rect {
        let c = |v: f32, max: usize| v.clamp(0., max as f32) as usize;
        Rect { x0: c(x - pad, w), y0: c(y - pad, h), x1: c(x + pad + 1., w), y1: c(y + pad + 1., h) }
    }
}

/// Where the shared picture lies on the output, as fractions of it: x, y, w, h.
pub type Place = (f32, f32, f32, f32);

const LASER_RADIUS: f32 = 7.;
const LASER_GLOW: f32 = 15.;

/// Paint `canvas` into `p`, only inside `clip`.
pub(crate) fn render(p: &mut Pixels, canvas: &Canvas, place: Place, clip: Rect) {
    p.clear(clip);
    let at = |(x, y): (f32, f32)| (place.0 + x * place.2, place.1 + y * place.3);
    for s in &canvas.strokes {
        let argb = premul(s.color, 255);
        let rad = (s.width / 2.).max(1.);
        let pts: Vec<(f32, f32)> = s.pts.iter().map(|&q| at(q)).collect();
        if pts.len() == 1 {
            p.disc(pts[0].0, pts[0].1, rad, argb, clip);
        }
        for w in pts.windows(2) {
            p.segment(w[0], w[1], rad, argb, clip);
        }
    }
    if let Some((x, y, _)) = canvas.laser {
        let (x, y) = at((x, y));
        p.disc(x, y, LASER_GLOW, premul(0xff3355, 90), clip);
        p.disc(x, y, LASER_RADIUS, premul(0xff2244, 255), clip);
        p.disc(x, y, LASER_RADIUS * 0.4, premul(0xffffff, 230), clip);
    }
}

/// The area `canvas` covers (for redrawing what changed).
#[cfg_attr(not(target_os = "linux"), allow(dead_code))] // used by the overlay
pub(crate) fn extent(canvas: &Canvas, place: Place, w: usize, h: usize) -> Option<Rect> {
    let at = |(x, y): (f32, f32)| (place.0 + x * place.2, place.1 + y * place.3);
    let mut r: Option<Rect> = None;
    let mut add = |x: f32, y: f32, pad: f32| {
        let n = Rect::around(x, y, pad, w, h);
        r = Some(r.map_or(n, |o| o.union(n)));
    };
    for s in &canvas.strokes {
        for &q in &s.pts {
            let (x, y) = at(q);
            add(x, y, s.width / 2. + 2.);
        }
    }
    if let Some((x, y, _)) = canvas.laser {
        let (x, y) = at((x, y));
        add(x, y, LASER_GLOW + 2.);
    }
    r
}

/// What the sharer's pointer does on the overlay.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tool {
    /// Nothing: clicks go through to the windows below.
    #[default]
    Off,
    /// The pointer shows as a laser dot.
    Laser,
    /// Dragging draws in this colour (0xRRGGBB).
    Pen(u32),
}

/// What the sharer did on the overlay.
#[derive(Clone, Debug, PartialEq)]
pub enum Local {
    /// Drawn or pointed: for the viewers.
    Ink(Ink),
    /// A right click put the tool away.
    ToolOff,
}

/// Called on the overlay's thread.
pub type OnLocal = Box<dyn Fn(Local) + Send>;


/// Paint the strokes of `canvas` over a BGRA picture of `w` × `h` (a screenshot of a
/// watched share).
pub fn paint_over(bgra: &mut [u8], w: usize, h: usize, canvas: &Canvas) {
    if bgra.len() < w * h * 4 {
        return;
    }
    let only_strokes = Canvas { laser: None, strokes: canvas.strokes.clone() };
    let mut p = Pixels::new(w, h);
    render(&mut p, &only_strokes, (0., 0., w as f32, h as f32), Rect { x0: 0, y0: 0, x1: w, y1: h });
    for (i, &argb) in p.px.iter().enumerate() {
        let a = argb >> 24;
        if a == 0 {
            continue;
        }
        let inv = 255 - a;
        let d = &mut bgra[i * 4..i * 4 + 4];
        for (c, shift) in [(0usize, 0u32), (1, 8), (2, 16)] {
            d[c] = (((argb >> shift) & 255) + (d[c] as u32 * inv + 127) / 255).min(255) as u8;
        }
        d[3] = 255;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canvas_applies_and_renders() {
        let mut c = Canvas::default();
        c.apply(&Ink::Stroke { id: 1, color: 0xff0000, width: 4., pts: vec![(0.1, 0.1)] });
        c.apply(&Ink::Stroke { id: 1, color: 0xff0000, width: 4., pts: vec![(0.9, 0.1)] });
        c.apply(&Ink::Laser { x: 0.5, y: 0.5 });
        assert_eq!(c.strokes[0].pts.len(), 2);
        let mut p = Pixels::new(100, 100);
        let all = Rect { x0: 0, y0: 0, x1: 100, y1: 100 };
        render(&mut p, &c, (0., 0., 100., 100.), all);
        assert_eq!(p.px[10 * 100 + 50] >> 24, 255, "the stroke is drawn");
        assert_eq!(p.px[50 * 100 + 50] >> 24, 255, "the laser is drawn");
        assert_eq!(p.px[90 * 100 + 90], 0, "the rest is clear");
        let e = extent(&c, (0., 0., 100., 100.), 100, 100).unwrap();
        assert!(e.x0 <= 8 && e.x1 >= 92);
        c.apply(&Ink::Clear);
        assert!(c.is_empty());
        let json = serde_json::to_string(&Ink::Laser { x: 0.5, y: 0.25 }).unwrap();
        assert_eq!(json, r#"{"t":"laser","x":0.5,"y":0.25}"#);
    }
}
