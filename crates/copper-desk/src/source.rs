//! What a share shows and how the app talks about it, the same on every system: the
//! sources (a screen, a window, an area), their sizes and the sharer's events. Listing
//! and capturing them is each system's own ([`crate::share`]).

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};

use crate::share::{focused_screen, sources};

pub(crate) static MAX_FPS_SETTING: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(60);

/// The frame rate cap of shares started from now on (Copper's settings: 30 or 60).
pub fn set_max_fps(fps: u32) {
    MAX_FPS_SETTING.store(fps.clamp(5, 60), std::sync::atomic::Ordering::Relaxed);
}

/// What the sharer reports to the app.
#[derive(Debug, Clone)]
pub enum ShareEvent {
    ViewerConnected { pipeline: &'static str },
    ViewerLeft,
    Error(String),
    /// The viewer drew or pointed (the overlay shows it already).
    Ink,
}

/// The output or window being shared.
#[derive(Debug, Clone)]
pub struct Screen {
    /// The output's name, or the window's title.
    pub name: String,
    /// Logical pixels for a window (its size in Hyprland), else the mode.
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

/// What to share: a whole output, or one window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Source {
    Screen { output: String },
    /// `address` as `hyprctl clients` prints it, `id` its `stableId` (the Wayland
    /// toplevel identifier); `monitor` is the output it is on.
    Window { address: String, id: String, class: String, title: String, monitor: String },
    /// A rectangle of an output, in its pixels (x, y, width, height).
    Area { output: String, rect: (u32, u32, u32, u32) },
}

/// Cut `bgra` (tight rows, `width` wide) to `rect`, clamped to the picture and even-sized.
pub fn crop_bgra(bgra: &[u8], width: usize, height: usize, rect: (u32, u32, u32, u32)) -> (Vec<u8>, usize, usize) {
    let x = (rect.0 as usize).min(width.saturating_sub(2));
    let y = (rect.1 as usize).min(height.saturating_sub(2));
    let w = (rect.2 as usize).min(width - x) & !1;
    let h = (rect.3 as usize).min(height - y) & !1;
    let mut out = Vec::with_capacity(w * h * 4);
    for row in bgra.chunks_exact(width * 4).skip(y).take(h) {
        out.extend_from_slice(&row[x * 4..(x + w) * 4]);
    }
    (out, w, h)
}

/// A source offered to the user, with what to show for it.
#[derive(Debug, Clone)]
pub struct SourceInfo {
    pub source: Source,
    pub screen: Screen,
    /// The output name, or the window's class.
    pub label: String,
    /// The window's title, or the monitor's description.
    pub detail: String,
    /// The focused monitor, or the focused window.
    pub focused: bool,
}

impl Source {
    /// Parse `screen:<output>`, `window:<address>` or `focused` (the CLI form).
    pub fn parse(s: &str) -> Result<Source> {
        if s == "focused" {
            return Ok(Source::Screen { output: focused_screen()?.name });
        }
        if let Some(o) = s.strip_prefix("screen:") {
            return Ok(Source::Screen { output: o.to_owned() });
        }
        if let Some(a) = s.strip_prefix("area:") {
            // area:<output>@<x>,<y>,<w>x<h>
            let (output, r) = a.split_once('@').context("area:<output>@<x>,<y>,<w>x<h>")?;
            let n: Vec<u32> = r.split([',', 'x']).map(|v| v.trim().parse()).collect::<std::result::Result<_, _>>().context("area numbers")?;
            let [x, y, w, h] = n[..] else { bail!("area:<output>@<x>,<y>,<w>x<h>") };
            if w < 16 || h < 16 {
                bail!("the area is too small");
            }
            return Ok(Source::Area { output: output.to_owned(), rect: (x, y, w, h) });
        }
        if let Some(a) = s.strip_prefix("window:") {
            let a = a.trim_start_matches("0x");
            return sources()?
                .into_iter()
                .map(|i| i.source)
                .find(|src| matches!(src, Source::Window { address, .. } if address.trim_start_matches("0x") == a))
                .context("no such window");
        }
        bail!("a source is screen:<output>, window:<address> or focused")
    }

    /// The short form [`Source::parse`] reads.
    pub fn key(&self) -> String {
        match self {
            Source::Screen { output } => format!("screen:{output}"),
            Source::Window { address, .. } => format!("window:{address}"),
            Source::Area { output, rect: (x, y, w, h) } => format!("area:{output}@{x},{y},{w}x{h}"),
        }
    }

    /// The part of the captured frame that is sent (an area), else all of it.
    pub fn crop(&self) -> Option<(u32, u32, u32, u32)> {
        match self {
            Source::Area { rect, .. } => Some(*rect),
            _ => None,
        }
    }

    /// What it looks like now: the output's mode, or the window's size and title.
    pub fn screen(&self) -> Result<Screen> {
        sources()?
            .into_iter()
            .find(|i| match (&i.source, self) {
                (Source::Screen { output: a }, Source::Screen { output: b }) => a == b,
                (Source::Window { address: a, .. }, Source::Window { address: b, .. }) => a == b,
                (Source::Screen { output: a }, Source::Area { output: b, .. }) => a == b,
                _ => false,
            })
            .map(|i| match self {
                Source::Area { output, rect, .. } => Screen { name: format!("{output} area"), width: rect.2, height: rect.3, scale: i.screen.scale },
                _ => i.screen,
            })
            .context("that screen or window is gone")
    }
}
