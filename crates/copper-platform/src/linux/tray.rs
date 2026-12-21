//! The tray icon as a StatusNotifierItem (as Signal and others use; the Omarchy bar shows
//! it with its tray widget). Moved from `crates/copper/src/tray.rs`.

use anyhow::Result;
use ksni::blocking::{Handle, TrayMethods};

use crate::tray::{Event, Item, Model, OnEvent};

struct Sni {
    model: Model,
    on: std::sync::Arc<OnEvent>,
}

impl ksni::Tray for Sni {
    fn id(&self) -> String {
        self.model.id.clone()
    }

    fn title(&self) -> String {
        self.model.title.clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip { title: self.model.tooltip.clone(), ..Default::default() }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.model.icons.iter().map(|i| ksni::Icon { width: i.width, height: i.height, data: i.argb.clone() }).collect()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        (self.on)(Event::Activate);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        self.model
            .items
            .iter()
            .map(|item| match item {
                Item::Action { id, label } => {
                    let id = *id;
                    StandardItem {
                        label: label.clone(),
                        activate: Box::new(move |t: &mut Self| (t.on)(Event::Item(id))),
                        ..Default::default()
                    }
                    .into()
                }
                Item::Check { id, label, checked } => {
                    let id = *id;
                    CheckmarkItem {
                        label: label.clone(),
                        checked: *checked,
                        activate: Box::new(move |t: &mut Self| (t.on)(Event::Item(id))),
                        ..Default::default()
                    }
                    .into()
                }
                Item::Separator => MenuItem::Separator,
            })
            .collect()
    }
}

pub struct Tray {
    handle: Handle<Sni>,
}

impl Tray {
    /// Register the icon; without a tray host it waits for one (the bar may start later).
    pub fn start(model: Model, on: OnEvent) -> Result<Tray> {
        let handle = Sni { model, on: std::sync::Arc::new(on) }.assume_sni_available(true).spawn()?;
        Ok(Tray { handle })
    }

    pub fn set(&self, model: Model) {
        self.handle.update(move |t| t.model = model);
    }
}
