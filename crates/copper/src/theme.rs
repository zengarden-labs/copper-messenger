//! Copper's look: the roles of the chosen theme (`copper_theme::Roles`), its fonts and the
//! text size. Flat and square, areas set apart by their fill (rail darkest, list, then
//! the content), a hairline only where two areas of one fill meet; the accent for the main
//! button, what is on and what is unread; blue for your own message boxes, the accent's
//! tint for agents'.

use gpui::{rgb, Hsla, SharedString};
use copper_quick::QuickConfig;
use copper_theme::{Palette, Roles};

#[derive(Clone)]
pub struct Theme {
    pub bg: Hsla,
    pub panel: Hsla,
    pub bar: Hsla,
    pub raised: Hsla,
    pub border: Hsla,
    /// Where two areas of one fill meet: the text colour at 7 %.
    pub hair: Hsla,
    /// What is selected: the open conversation, the chosen option.
    pub sel: Hsla,
    /// The fill of our own message boxes, and of an agent's.
    pub sent: Hsla,
    pub agent: Hsla,
    /// A card on the ground.
    pub card: Hsla,
    /// The line round a quiet button or a choice.
    pub edge: Hsla,
    pub text: Hsla,
    pub bright: Hsla,
    pub muted: Hsla,
    /// The accent as a fill, as text, and the text on it.
    pub accent: Hsla,
    pub accent_text: Hsla,
    pub on_accent: Hsla,
    pub accent_bg: Hsla,
    pub red: Hsla,
    pub green: Hsla,
    pub yellow: Hsla,
    pub magenta: Hsla,
    pub cyan: Hsla,
    pub blue: Hsla,
    pub font: SharedString,
    /// Titles and headlines.
    pub title: SharedString,
    pub size: f32,
}

fn c(v: u32) -> Hsla {
    rgb(v).into()
}

/// Copper's fonts, embedded in the binary.
pub const FONTS: &[&[u8]] = &[
    include_bytes!("../../../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../../../assets/fonts/Inter-Italic.ttf"),
    include_bytes!("../../../assets/fonts/SpaceGrotesk-Medium.ttf"),
    include_bytes!("../../../assets/fonts/SpaceGrotesk-Bold.ttf"),
];

/// The palette the settings ask for: a named theme, or the desktop's; the user's accent.
pub fn palette(q: &QuickConfig) -> Palette {
    let p = match q.theme.as_str() {
        copper_theme::DESKTOP if copper_theme::name().is_some() || copper_theme::stamp().is_some() => copper_theme::current(),
        name => copper_theme::named(name).or_else(|| copper_theme::named(copper_theme::COPPER)).unwrap_or_default(),
    };
    match copper_theme::colour(&q.accent) {
        Some(a) => p.with_accent(a),
        None => p,
    }
}

impl Theme {
    pub fn of(q: &QuickConfig) -> Theme {
        let p = palette(q);
        let r = Roles::of(&p);
        let (font, title) = if q.font == "terminal" {
            let f = SharedString::from(copper_theme::font_family());
            (f.clone(), f)
        } else {
            ("Inter".into(), "Space Grotesk".into())
        };
        let size = match q.text_size.as_str() {
            "small" => 13.,
            "large" => 16.,
            _ => 14.,
        };
        Theme {
            bg: c(r.ground),
            panel: c(r.list),
            bar: c(r.rail),
            raised: c(r.raised),
            border: c(r.hair),
            hair: c(r.hair),
            sel: c(r.raised),
            sent: c(r.mine),
            agent: c(r.agent),
            card: c(r.card),
            edge: c(r.edge),
            text: c(r.text),
            bright: c(r.text),
            muted: c(r.quiet),
            accent: c(r.accent),
            accent_text: c(r.accent_text),
            on_accent: c(r.on_accent),
            accent_bg: c(r.agent),
            red: c(r.danger),
            green: c(r.good),
            yellow: c(r.attention),
            magenta: c(r.new_ground),
            cyan: c(r.information),
            blue: c(r.information),
            font,
            title,
            size,
        }
    }
}
