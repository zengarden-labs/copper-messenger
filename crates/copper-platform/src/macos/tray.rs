//! The tray icon in the menu bar (NSStatusItem through `tray-icon`, which Windows will use
//! too). A click on the icon is [`Event::Activate`]; the menu opens with a right click.
//! Made and changed on the main thread (GPUI's).

use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::tray::{Event, Item, Model, OnEvent};

/// The menu bar is 22 points high: a 44 pixel picture for Retina screens.
const SIDE: i32 = 44;

pub struct Tray {
    icon: TrayIcon,
    /// The item ids of the menu shown, for the menu's events.
    ids: Arc<Mutex<Vec<&'static str>>>,
    shown: Mutex<Model>,
}

fn icon(model: &Model) -> Option<tray_icon::Icon> {
    let i = model.icon_near(SIDE)?;
    tray_icon::Icon::from_rgba(i.rgba(), i.width as u32, i.height as u32).ok()
}

fn menu(model: &Model) -> Result<Menu> {
    let menu = Menu::new();
    for item in &model.items {
        match item {
            Item::Action { id, label } => menu.append(&MenuItem::with_id(*id, label, true, None))?,
            Item::Check { id, label, checked } => {
                menu.append(&CheckMenuItem::with_id(*id, label, true, *checked, None))?
            }
            Item::Separator => menu.append(&PredefinedMenuItem::separator())?,
        }
    }
    Ok(menu)
}

fn ids(model: &Model) -> Vec<&'static str> {
    model
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Action { id, .. } | Item::Check { id, .. } => Some(*id),
            Item::Separator => None,
        })
        .collect()
}

impl Tray {
    pub fn start(model: Model, on: OnEvent) -> Result<Tray> {
        let on = Arc::new(on);
        let ids = Arc::new(Mutex::new(ids(&model)));
        let icon = TrayIconBuilder::new()
            .with_tooltip(&model.tooltip)
            .with_icon(icon(&model).context("no tray picture")?)
            .with_menu(Box::new(menu(&model)?))
            .with_menu_on_left_click(false)
            .build()
            .context("no menu bar icon")?;
        let o = on.clone();
        TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                o(Event::Activate);
            }
        }));
        let known = ids.clone();
        MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
            let id = known.lock().unwrap().iter().copied().find(|i| *i == e.id.as_ref());
            if let Some(id) = id {
                on(Event::Item(id));
            }
        }));
        Ok(Tray { icon, ids, shown: Mutex::new(model) })
    }

    pub fn set(&self, model: Model) {
        let mut shown = self.shown.lock().unwrap();
        if *shown == model {
            return;
        }
        if shown.icons != model.icons {
            let _ = self.icon.set_icon(icon(&model));
        }
        if shown.tooltip != model.tooltip {
            let _ = self.icon.set_tooltip(Some(&model.tooltip));
        }
        if shown.items != model.items {
            if let Ok(m) = menu(&model) {
                self.icon.set_menu(Some(Box::new(m)));
                *self.ids.lock().unwrap() = ids(&model);
            }
        }
        *shown = model;
    }
}
