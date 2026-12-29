//! Copper's icon in the system tray (StatusNotifierItem, as Signal and others use; the
//! Omarchy bar shows it with its tray widget). The icon is the logo, white, with its dot
//! in the status colour: verdigris online, copper with unread
//! messages, red offline, grey invisible. A click opens or closes the window; the menu
//! has the rest.

use futures::channel::mpsc::UnboundedSender;
use ksni::blocking::{Handle, TrayMethods};

use crate::app::AppMsg;

/// What the tray asks of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    Toggle,
    Open,
    Invisible,
    StartAtLogin,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Online,
    Unread,
    Offline,
    Invisible,
}

impl Status {
    pub fn rgb(self) -> u32 {
        match self {
            Status::Online => 0x4fc3aa,
            Status::Unread => 0xd8743a,
            Status::Offline => 0xf7768e,
            Status::Invisible => 0x7a7f8a,
        }
    }
}

/// What the tray shows; the app sets it, the tray renders it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Look {
    pub status: Status,
    pub fg: u32,
    pub unread: u32,
    pub invisible: bool,
    pub start_at_login: bool,
}

pub struct CopperTray {
    tx: UnboundedSender<AppMsg>,
    look: Look,
}

impl CopperTray {
    fn send(&self, a: TrayAction) {
        let _ = self.tx.unbounded_send(AppMsg::Tray(a));
    }
}

impl ksni::Tray for CopperTray {
    fn id(&self) -> String {
        "copper".into()
    }

    fn title(&self) -> String {
        "Copper".into()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        let title = match self.look.status {
            Status::Unread => format!("Copper · {} unread", self.look.unread),
            Status::Offline => "Copper · offline".into(),
            Status::Invisible => "Copper · invisible".into(),
            Status::Online => "Copper".into(),
        };
        ksni::ToolTip { title, ..Default::default() }
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        [16, 22, 24, 32, 48, 64].iter().map(|&n| icon(n, 0xffffff, self.look.status.rgb())).collect()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(TrayAction::Toggle);
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;
        vec![
            StandardItem { label: "Open Copper".into(), activate: Box::new(|t: &mut Self| t.send(TrayAction::Open)), ..Default::default() }.into(),
            MenuItem::Separator,
            CheckmarkItem {
                label: "Invisible".into(),
                checked: self.look.invisible,
                activate: Box::new(|t: &mut Self| t.send(TrayAction::Invisible)),
                ..Default::default()
            }
            .into(),
            CheckmarkItem {
                label: "Start at login".into(),
                checked: self.look.start_at_login,
                activate: Box::new(|t: &mut Self| t.send(TrayAction::StartAtLogin)),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem { label: "Quit Copper".into(), activate: Box::new(|t: &mut Self| t.send(TrayAction::Quit)), ..Default::default() }.into(),
        ]
    }
}

pub struct Tray {
    handle: Option<Handle<CopperTray>>,
    look: Option<Look>,
}

impl Tray {
    /// Register the icon; without a tray host it waits for one (the bar may start later).
    /// `COPPER_TRAY=0` leaves it out (tests on the user's session bus, whose tray is
    /// the real bar's).
    pub fn start(tx: UnboundedSender<AppMsg>, look: Look) -> Tray {
        if std::env::var("COPPER_TRAY").is_ok_and(|v| v == "0") {
            return Tray { handle: None, look: Some(look) };
        }
        let t = CopperTray { tx, look: look.clone() };
        let handle = match t.assume_sni_available(true).spawn() {
            Ok(h) => Some(h),
            Err(e) => {
                tracing::info!("no tray icon: {e}");
                None
            }
        };
        Tray { handle, look: Some(look) }
    }


    pub fn set(&mut self, look: Look) {
        if self.look.as_ref() == Some(&look) {
            return;
        }
        if let Some(h) = &self.handle {
            let l = look.clone();
            h.update(move |t| t.look = l);
        }
        self.look = Some(look);
    }
}

/// The logo (as scripts/icon.py): a white 10-cell square with rounded corners, cut by
/// the dark spiral (transparent), the dot inside in the status colour, half a cell of
/// margin (a tenth bigger than the app icon: user, 2026-12-01).
const N: f32 = 11.;
const PAD: f32 = 0.5;
const R: f32 = 1.5;
const CUT: [[f32; 4]; 5] = [[7., 0., 8., 2.], [2., 2., 8., 3.], [2., 3., 3., 7.], [7., 3., 8., 7.], [0., 7., 8., 8.]];
const DOT: [f32; 4] = [3., 3., 7., 7.];

/// What is at (x, y), in cells of the drawing: 0 nothing, 1 the white, 2 the dot.
fn logo_at(x: f32, y: f32) -> u8 {
    let inside = |r: &[f32; 4]| x >= r[0] && x < r[2] && y >= r[1] && y < r[3];
    if !(0. ..10.).contains(&x) || !(0. ..10.).contains(&y) {
        return 0;
    }
    // The rounded corners.
    let (cx, cy) = (x.clamp(R, 10. - R), y.clamp(R, 10. - R));
    if (x - cx).powi(2) + (y - cy).powi(2) > R * R {
        return 0;
    }
    if inside(&DOT) {
        2
    } else if CUT.iter().any(inside) {
        0
    } else {
        1
    }
}

/// An `n`×`n` ARGB32 icon of the logo, 4×4 samples a pixel for smooth corners.
pub fn icon(n: i32, fg: u32, dot: u32) -> ksni::Icon {
    let mut data = vec![0u8; (n * n * 4) as usize];
    let per = N / n as f32;
    for py in 0..n {
        for px in 0..n {
            let (mut a, mut rgb) = (0u32, [0u32; 3]);
            for sy in 0..4 {
                for sx in 0..4 {
                    let x = (px as f32 + (sx as f32 + 0.5) / 4.) * per - PAD;
                    let y = (py as f32 + (sy as f32 + 0.5) / 4.) * per - PAD;
                    let c = match logo_at(x, y) {
                        1 => fg,
                        2 => dot,
                        _ => continue,
                    };
                    a += 1;
                    rgb[0] += (c >> 16) & 0xff;
                    rgb[1] += (c >> 8) & 0xff;
                    rgb[2] += c & 0xff;
                }
            }
            if a > 0 {
                let i = ((py * n + px) * 4) as usize;
                data[i..i + 4].copy_from_slice(&[(a * 255 / 16) as u8, (rgb[0] / a) as u8, (rgb[1] / a) as u8, (rgb[2] / a) as u8]);
            }
        }
    }
    ksni::Icon { width: n, height: n, data }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_shows_the_dot_apart() {
        for n in [16, 22, 24, 32, 64] {
            let i = icon(n, 0xffffff, 0xff0000);
            assert_eq!(i.data.len(), (n * n * 4) as usize);
            // Down the middle of the dot: margin, white, the cut, the dot, the cut, white, margin.
            let x = n / 2;
            let mut column: Vec<char> = (0..n)
                .map(|y| match &i.data[((y * n + x) * 4) as usize..][..4] {
                    [a, ..] if *a < 0x80 => '.',
                    [_, r, g, _] if *r > 0xc0 && *g < 0x40 => 'd',
                    [_, r, g, _] if *r > 0xc0 && *g > 0xc0 => 'w',
                    _ => '?',
                })
                .filter(|c| *c != '?')
                .collect();
            column.dedup();
            let column: String = column.into_iter().collect();
            assert_eq!(column, ".w.d.w.", "n={n}");
        }
        // The corners are round: the square's very corner is empty.
        assert_eq!(logo_at(0.05, 0.05), 0);
        assert_eq!(logo_at(1.5, 0.5), 1);
    }
}
