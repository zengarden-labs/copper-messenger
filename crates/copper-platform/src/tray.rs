//! Copper's icon in the system tray (Linux: StatusNotifierItem; macOS: the menu bar). The
//! app says what it shows ([`Model`]: the icon, a tooltip, the menu); each system draws it
//! and reports clicks ([`Event`]).

use anyhow::Result;

use crate::imp;

/// An ARGB32 picture (big-endian bytes: alpha, red, green, blue), as StatusNotifierItem
/// takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub width: i32,
    pub height: i32,
    pub argb: Vec<u8>,
}

impl Icon {
    /// The same picture as RGBA bytes.
    pub fn rgba(&self) -> Vec<u8> {
        self.argb.chunks_exact(4).flat_map(|p| [p[1], p[2], p[3], p[0]]).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Action { id: &'static str, label: String },
    Check { id: &'static str, label: String, checked: bool },
    Separator,
}

/// What the tray shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub title: String,
    pub tooltip: String,
    /// The same picture in several sizes; each system takes the one it needs.
    pub icons: Vec<Icon>,
    pub items: Vec<Item>,
}

impl Model {
    /// The icon nearest `side` pixels.
    pub fn icon_near(&self, side: i32) -> Option<&Icon> {
        self.icons.iter().min_by_key(|i| (i.height - side).abs())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The icon itself was clicked.
    Activate,
    /// A menu item, by its id.
    Item(&'static str),
}

pub struct Tray(imp::tray::Tray);

impl Tray {
    /// Show the icon. `on_event` may be called from another thread.
    pub fn start(model: Model, on_event: impl Fn(Event) + Send + Sync + 'static) -> Result<Tray> {
        imp::tray::Tray::start(model, Box::new(on_event)).map(Tray)
    }

    /// Show a new model.
    pub fn set(&self, model: Model) {
        self.0.set(model)
    }
}

pub(crate) type OnEvent = Box<dyn Fn(Event) + Send + Sync>;
