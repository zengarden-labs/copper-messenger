//! Omarchy keeps the active theme in `~/.local/state/omarchy/current/theme/`; its
//! `colors.toml` holds the palette as `key = "#rrggbb"` lines. Copper follows it when asked
//! ("same as the desktop"), or uses a theme of its own: the ones in `android/themes/`,
//! built in, and the user's files in `~/.config/copper/themes/`, all with the same keys.
//! The terminal's font comes from Alacritty's config, which `omarchy-font-set` keeps
//! current.
//!
//! [`Roles`] are the colours the interface draws with, taken from a palette; text that
//! would be hard to read is moved away from its ground until it has enough contrast.

use std::path::PathBuf;
use std::time::SystemTime;

/// Colors as 0xRRGGBB.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub dark: bool,
    pub accent: u32,
    pub selection: u32,
    pub muted: u32,
    pub background: u32,
    pub dark_background: u32,
    pub darker_background: u32,
    pub lighter_background: u32,
    pub foreground: u32,
    pub dark_foreground: u32,
    pub bright_foreground: u32,
    pub red: u32,
    pub yellow: u32,
    pub green: u32,
    pub cyan: u32,
    pub magenta: u32,
    pub orange: u32,
    pub blue: u32,
}

impl Default for Palette {
    /// Tokyo Night, Omarchy's default theme.
    fn default() -> Self {
        Palette {
            dark: true,
            accent: 0x7aa2f7,
            selection: 0x292e42,
            muted: 0x414868,
            background: 0x1a1b26,
            dark_background: 0x13141c,
            darker_background: 0x0e0e14,
            lighter_background: 0x24283b,
            foreground: 0xa9b1d6,
            dark_foreground: 0x565f89,
            bright_foreground: 0xc0caf5,
            red: 0xf7768e,
            yellow: 0xe0af68,
            green: 0x9ece6a,
            cyan: 0x449dab,
            magenta: 0xad8ee6,
            orange: 0xff9e64,
            blue: 0x7aa2f7,
        }
    }
}

fn hex(v: &str) -> Option<u32> {
    let v = v.trim().trim_matches('"').trim_start_matches('#');
    (v.len() == 6).then(|| u32::from_str_radix(v, 16).ok()).flatten()
}

/// Mix two colors: `t` = 0 gives `a`, 1 gives `b`.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |c: u32, s: u32| ((c >> s) & 0xff) as f32;
    let one = |s: u32| ((ch(a, s) + (ch(b, s) - ch(a, s)) * t).round() as u32) << s;
    one(16) | one(8) | one(0)
}

impl Palette {
    /// Read a `colors.toml`. Missing keys keep the default, and the derived shades follow
    /// the background so a partial theme still reads well.
    pub fn parse(text: &str) -> Palette {
        let mut p = Palette::default();
        let mut seen_shades = (false, false, false);
        let (mut seen_orange, mut seen_blue) = (false, false);
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            if k == "mode" {
                p.dark = v.trim_matches('"') != "light";
                continue;
            }
            let Some(c) = hex(v) else { continue };
            match k {
                "accent" => p.accent = c,
                "selection" => p.selection = c,
                "muted" => p.muted = c,
                "background" => p.background = c,
                "dark_background" => (p.dark_background, seen_shades.0) = (c, true),
                "darker_background" => (p.darker_background, seen_shades.1) = (c, true),
                "lighter_background" => (p.lighter_background, seen_shades.2) = (c, true),
                "foreground" => p.foreground = c,
                "dark_foreground" => p.dark_foreground = c,
                "bright_foreground" => p.bright_foreground = c,
                "red" => p.red = c,
                "yellow" => p.yellow = c,
                "green" => p.green = c,
                "cyan" => p.cyan = c,
                "magenta" => p.magenta = c,
                "orange" => (p.orange, seen_orange) = (c, true),
                "blue" => (p.blue, seen_blue) = (c, true),
                _ => {}
            }
        }
        let toward = if p.dark { 0x000000 } else { 0xffffff };
        if !seen_shades.0 {
            p.dark_background = mix(p.background, toward, 0.25);
        }
        if !seen_shades.1 {
            p.darker_background = mix(p.background, toward, 0.45);
        }
        if !seen_shades.2 {
            p.lighter_background = mix(p.background, p.foreground, 0.08);
        }
        // Themes without these two: between their neighbours.
        if !seen_orange {
            p.orange = mix(p.red, p.yellow, 0.5);
        }
        if !seen_blue {
            p.blue = mix(p.cyan, p.magenta, 0.4);
        }
        p
    }

    /// The palette with `colors.toml`'s keys, as the phone takes it.
    pub fn to_map(&self) -> std::collections::BTreeMap<&'static str, String> {
        [
            ("accent", self.accent),
            ("background", self.background),
            ("dark_background", self.dark_background),
            ("darker_background", self.darker_background),
            ("lighter_background", self.lighter_background),
            ("foreground", self.foreground),
            ("dark_foreground", self.dark_foreground),
            ("bright_foreground", self.bright_foreground),
            ("red", self.red),
            ("yellow", self.yellow),
            ("orange", self.orange),
            ("green", self.green),
            ("cyan", self.cyan),
            ("blue", self.blue),
            ("magenta", self.magenta),
        ]
        .into_iter()
        .map(|(k, c)| (k, format!("#{c:06x}")))
        .collect()
    }

    /// The same palette with another accent.
    pub fn with_accent(mut self, accent: u32) -> Palette {
        self.accent = accent;
        self
    }
}

/// Relative luminance (WCAG), 0 black to 1 white.
fn lum(c: u32) -> f32 {
    let f = |s: u32| {
        let v = ((c >> s) & 0xff) as f32 / 255.;
        if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
}

/// The contrast between two colours, 1 (none) to 21.
pub fn contrast(a: u32, b: u32) -> f32 {
    let (a, b) = (lum(a), lum(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `c`, moved toward white (dark themes) or black until it reads on `ground`.
pub fn readable(c: u32, ground: u32, dark: bool, least: f32) -> u32 {
    let to = if dark { 0xffffff } else { 0x000000 };
    (0..=40).map(|i| mix(c, to, i as f32 / 40.)).find(|x| contrast(*x, ground) >= least).unwrap_or(to)
}

fn hue(c: u32) -> f32 {
    let [r, g, b] = [16, 8, 0].map(|s: u32| ((c >> s) & 0xff) as f32 / 255.);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    let d = hi - lo;
    if d <= f32::EPSILON {
        return 0.;
    }
    let h = if hi == r { ((g - b) / d).rem_euclid(6.) } else if hi == g { (b - r) / d + 2. } else { (r - g) / d + 4. };
    h / 6.
}

/// What the interface draws with (the page "Copper, screen by screen", section 2). The
/// screens know these roles, never a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Roles {
    pub dark: bool,
    pub rail: u32,
    pub list: u32,
    pub ground: u32,
    pub card: u32,
    pub raised: u32,
    /// A field to type in.
    pub well: u32,
    pub hair: u32,
    pub edge: u32,
    pub text: u32,
    pub quiet: u32,
    pub accent: u32,
    /// The accent as text.
    pub accent_text: u32,
    /// Your message boxes, and an agent's.
    pub mine: u32,
    pub agent: u32,
    pub good: u32,
    pub attention: u32,
    pub information: u32,
    pub new_ground: u32,
    pub danger: u32,
    /// Text on a fill of the accent.
    pub on_accent: u32,
}

impl Roles {
    pub fn of(p: &Palette) -> Roles {
        let d = p.dark;
        let (bg, fg, raised) = (p.background, p.foreground, p.lighter_background);
        let pick = |dark: f32, light: f32| if d { dark } else { light };
        // Every text must read on every fill it sits on.
        let read = |c| [p.darker_background, p.dark_background, bg, raised].into_iter().fold(c, |c, g| readable(c, g, d, 4.5));
        let turn = (hue(p.accent) - hue(p.blue)).abs();
        // A blue accent would make an agent's box look like yours: orange there.
        let warm = if turn.min(1. - turn) < 0.1 { p.orange } else { p.accent };
        let mine = mix(bg, p.blue, pick(0.22, 0.20));
        let agent = mix(bg, warm, pick(0.17, 0.20));
        let quiet = readable(readable(read(p.dark_foreground), mine, d, 4.5), agent, d, 4.5);
        let accent_text = readable(readable(read(mix(p.accent, fg, 0.12)), agent, d, 4.5), mine, d, 4.5);
        let ink = if d { p.darker_background } else { 0x1a1a1a };
        Roles {
            dark: d,
            rail: p.darker_background,
            list: p.dark_background,
            ground: bg,
            card: mix(bg, raised, 0.45),
            raised,
            well: if d { p.darker_background } else { 0xffffff },
            hair: mix(bg, fg, 0.13),
            edge: mix(bg, fg, 0.30),
            text: readable(readable(read(fg), raised, d, pick(7., 5.5)), mine, d, 4.5),
            quiet,
            accent: p.accent,
            accent_text,
            mine,
            agent,
            good: read(p.green),
            attention: read(p.yellow),
            information: read(p.blue),
            new_ground: read(p.magenta),
            danger: read(p.red),
            on_accent: on(p.accent, ink),
        }
    }
}

/// Text on a coloured fill: `ink` or white, whichever reads better.
pub fn on(fill: u32, ink: u32) -> u32 {
    if contrast(ink, fill) >= contrast(0xffffff, fill) { ink } else { 0xffffff }
}

/// Copper's own theme, where a new install starts.
pub const COPPER: &str = "copper";
/// The choice that follows Omarchy's current theme.
pub const DESKTOP: &str = "desktop";

macro_rules! built_in {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_str!(concat!("../../../android/themes/", $name, ".toml")))),*]
    };
}

/// The themes in the binary: Copper's, the phone's blue one, then Omarchy's.
const BUILT_IN: &[(&str, &str)] = built_in![
    "copper", "cupric", "catppuccin", "catppuccin-latte", "ethereal", "everforest", "flexoki-light", "gruvbox", "hackerman", "jade-horse", "kanagawa",
    "last-horizon", "lumon", "lupine", "matte-black", "miasma", "nord", "retro-82", "ristretto", "rose-pine", "solitude", "starship", "tokyo-night",
    "vantablack", "white",
];

/// "tokyo-night" → "Tokyo Night".
pub fn title(name: &str) -> String {
    name.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where the user's own themes live: `~/.config/copper/themes/<name>.toml`.
pub fn user_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| Some(home()?.join(".config")))?;
    Some(base.join("copper/themes"))
}

/// Every theme to choose from, Copper's first, the user's own last.
pub fn names() -> Vec<String> {
    let mut v: Vec<String> = BUILT_IN.iter().map(|(n, _)| (*n).to_owned()).collect();
    let mut own: Vec<String> = user_dir()
        .and_then(|d| std::fs::read_dir(d).ok())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.path().file_name()?.to_str()?.strip_suffix(".toml").map(str::to_owned))
        .filter(|n| !v.contains(n))
        .collect();
    own.sort();
    v.extend(own);
    v
}

/// A theme by name, built in or the user's.
pub fn named(name: &str) -> Option<Palette> {
    if let Some((_, text)) = BUILT_IN.iter().find(|(n, _)| *n == name) {
        return Some(Palette::parse(text));
    }
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        return None;
    }
    let text = std::fs::read_to_string(user_dir()?.join(format!("{name}.toml"))).ok()?;
    check(&text).ok()?;
    Some(Palette::parse(&text))
}

/// Whether a theme file can be used; else which line is wrong, or what it misses.
pub fn check(text: &str) -> Result<(), String> {
    let mut seen = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', '[']) {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("line {}: “{line}” is not key = \"#rrggbb\"", i + 1));
        };
        let (k, v) = (k.trim(), v.trim());
        if v.contains('#') && hex(v.split_once(" #").filter(|(a, _)| a.contains('#')).map_or(v, |(a, _)| a)).is_none() {
            return Err(format!("line {}: {v} is not a colour (\"#rrggbb\")", i + 1));
        }
        seen.push(k.to_owned());
    }
    match ["accent", "background", "foreground"].into_iter().find(|k| !seen.iter().any(|s| s == k)) {
        Some(k) => Err(format!("it has no {k}")),
        None => Ok(()),
    }
}

/// Copy a theme file next to the user's others; its name there.
pub fn import(path: &std::path::Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    check(&text)?;
    // Omarchy calls every theme's file colors.toml: the folder has the name there.
    let stem = |p: &std::path::Path| p.file_stem().and_then(|s| s.to_str()).map(str::to_owned);
    let name = stem(path).filter(|n| n != "colors").or_else(|| stem(path.parent()?)).unwrap_or_else(|| "theme".into());
    let name: String = name.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let name = name.trim_matches('-').to_owned();
    let name = if name.is_empty() || BUILT_IN.iter().any(|(n, _)| *n == name) { format!("my-{name}").trim_end_matches('-').to_owned() } else { name };
    let dir = user_dir().ok_or("no config folder")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{name}.toml")), text).map_err(|e| e.to_string())?;
    Ok(name)
}

/// "#d8743a" → 0xd8743a.
pub fn colour(text: &str) -> Option<u32> {
    hex(text)
}

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

pub fn colors_path() -> Option<PathBuf> {
    Some(home()?.join(".local/state/omarchy/current/theme/colors.toml"))
}

/// The current Omarchy theme's name (`catppuccin`, …), when Omarchy is here.
pub fn name() -> Option<String> {
    let t = std::fs::read_to_string(home()?.join(".local/state/omarchy/current/theme.name")).ok()?;
    Some(t.trim().to_owned()).filter(|t| !t.is_empty())
}

/// The theme file's modification time, to notice `omarchy-theme-set`.
pub fn stamp() -> Option<SystemTime> {
    std::fs::metadata(colors_path()?).and_then(|m| m.modified()).ok()
}

/// The current Omarchy palette, or the default when Omarchy is not here.
pub fn current() -> Palette {
    colors_path().and_then(|p| std::fs::read_to_string(p).ok()).map(|t| Palette::parse(&t)).unwrap_or_default()
}

/// The terminal font family (`[font] normal = { family = "…" }` in Alacritty's config).
pub fn font_family() -> String {
    const FALLBACK: &str = "JetBrainsMono Nerd Font";
    let Some(text) = home().and_then(|h| std::fs::read_to_string(h.join(".config/alacritty/alacritty.toml")).ok())
    else {
        return FALLBACK.into();
    };
    text.lines()
        .filter(|l| l.trim_start().starts_with("normal"))
        .find_map(|l| {
            let rest = &l[l.find("family")? + 6..];
            let start = rest.find('"')? + 1;
            let end = rest[start..].find('"')? + start;
            Some(rest[start..end].to_owned())
        })
        .unwrap_or_else(|| FALLBACK.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_omarchy_colors() {
        let p = Palette::parse("mode = \"light\"\naccent = \"#123456\"\nbackground = \"#ffffff\"\n# comment\nbogus\n");
        assert!(!p.dark);
        assert_eq!(p.accent, 0x123456);
        assert_eq!(p.background, 0xffffff);
        // Shades not given are derived from the background.
        assert_eq!(p.dark_background, 0xffffff);
    }

    /// Every built-in theme: text reads at 4.5 to 1 on every fill it is drawn on.
    #[test]
    fn every_theme_reads() {
        for n in BUILT_IN.iter().map(|(n, _)| *n) {
            let r = Roles::of(&named(n).unwrap());
            let grounds = [r.rail, r.list, r.ground, r.card, r.raised];
            for (what, c) in [("text", r.text), ("quiet", r.quiet), ("accent", r.accent_text), ("good", r.good), ("attention", r.attention), ("information", r.information), ("new ground", r.new_ground), ("danger", r.danger)] {
                for g in grounds {
                    assert!(contrast(c, g) >= 4.49, "{n}: {what} {c:06x} on {g:06x}: {}", contrast(c, g));
                }
            }
            for b in [r.mine, r.agent] {
                for c in [r.text, r.quiet, r.accent_text] {
                    assert!(contrast(c, b) >= 4.49, "{n}: {c:06x} on the box {b:06x}: {}", contrast(c, b));
                }
            }
            assert!(contrast(r.on_accent, r.accent) >= 4.0, "{n}: button {:06x} on {:06x}: {}", r.on_accent, r.accent, contrast(r.on_accent, r.accent));
        }
    }

    #[test]
    fn theme_files_are_checked() {
        assert_eq!(check("accent = \"#112233\"\nbackground = \"#000000\"\nforeground = \"#ffffff\" # text\n"), Ok(()));
        assert!(check("accent = \"#1122\"\n").unwrap_err().starts_with("line 1"));
        assert_eq!(check("accent = \"#112233\"\n").unwrap_err(), "it has no background");
        assert_eq!(title("tokyo-night"), "Tokyo Night");
        assert!(named("../x").is_none());
    }

    #[test]
    fn a_blue_accent_leaves_agents_warm() {
        let r = Roles::of(&named("tokyo-night").unwrap());
        assert_ne!(r.mine, r.agent);
        assert!((r.agent >> 16) & 0xff > r.agent & 0xff, "warm: {:06x}", r.agent);
    }

    #[test]
    fn mix_ends() {
        assert_eq!(mix(0x000000, 0xffffff, 0.0), 0x000000);
        assert_eq!(mix(0x000000, 0xffffff, 1.0), 0xffffff);
        assert_eq!(mix(0x000000, 0xff0000, 0.5), 0x800000);
    }

    /// Every built-in theme's roles, as `roles.txt` keeps them: the phone's copy of
    /// `Roles::of` is tested against the same file. `UPDATE_ROLES=1` writes it again.
    #[test]
    fn roles_are_the_ones_the_phone_is_tested_with() {
        let mut out = String::new();
        for (name, _) in BUILT_IN {
            let r = Roles::of(&named(name).unwrap());
            let all = [
                r.rail, r.list, r.ground, r.card, r.raised, r.well, r.hair, r.edge, r.text, r.quiet, r.accent, r.accent_text, r.on_accent, r.mine, r.agent, r.good, r.attention, r.information,
                r.new_ground, r.danger,
            ];
            out += &format!("{name} {}\n", all.map(|c| format!("{c:06x}")).join(" "));
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/roles.txt");
        if std::env::var_os("UPDATE_ROLES").is_some() {
            std::fs::write(path, &out).unwrap();
        }
        assert_eq!(std::fs::read_to_string(path).unwrap(), out);
    }
}
