//! Copper on Omarchy (Linux), without a package or the install script: the launcher entry and
//! icons (written at every start when missing or stale), and on request the pieces the
//! setup banner offers: the tray icon pinned in the Omarchy bar, Super+Alt+M, and
//! starting at login (a systemd user unit, as Omarchy's session runs under uwsm).
//!
//! Each piece names the `copper` to run. Installed with mise that is the shim, which follows
//! upgrades; otherwise the running binary. A piece that names another binary is rewritten
//! at start, so moving Copper does not break them.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};

use super::{exe, test_profile, write_if_changed, xdg};

// ---- Launcher ---------------------------------------------------------------

const DESKTOP: &str = include_str!("../../../../assets/copper.desktop");
const ICONS: &[(&str, &[u8])] = &[
    ("scalable/apps/copper.svg", include_bytes!("../../../../assets/icon/copper.svg")),
    ("32x32/apps/copper.png", include_bytes!("../../../../assets/icon/copper-32.png")),
    ("48x48/apps/copper.png", include_bytes!("../../../../assets/icon/copper-48.png")),
    ("64x64/apps/copper.png", include_bytes!("../../../../assets/icon/copper-64.png")),
    ("128x128/apps/copper.png", include_bytes!("../../../../assets/icon/copper-128.png")),
    ("256x256/apps/copper.png", include_bytes!("../../../../assets/icon/copper-256.png")),
    ("512x512/apps/copper.png", include_bytes!("../../../../assets/icon/copper-512.png")),
];

/// The launcher entry and icons, so the app launcher finds Copper.
pub fn ensure_launcher() -> Result<()> {
    let data = xdg("XDG_DATA_HOME", ".local/share");
    let desktop = DESKTOP.replace("@BIN@", &exe().to_string_lossy());
    let mut changed = write_if_changed(&data.join("applications/copper.desktop"), desktop.as_bytes())?;
    for (path, bytes) in ICONS {
        changed |= write_if_changed(&data.join("icons/hicolor").join(path), bytes)?;
    }
    if changed {
        let _ = Command::new("gtk-update-icon-cache").arg("-q").arg(data.join("icons/hicolor")).stderr(Stdio::null()).status();
    }
    Ok(())
}

// ---- Start at login -----------------------------------------------------------

const UNIT: &str = "copper.service";

fn unit_path() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("systemd/user").join(UNIT)
}

fn unit_text() -> String {
    format!(
        "# Written by Copper (Start at login).
[Unit]
Description=Copper, a Jami client
PartOf=graphical-session.target
After=graphical-session.target

[Service]
ExecStart={} --hidden
Restart=on-failure

[Install]
WantedBy=graphical-session.target
",
        exe().display()
    )
}

fn systemctl(args: &[&str]) -> bool {
    Command::new("systemctl").arg("--user").args(args).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
}

pub fn starts_at_login() -> bool {
    !test_profile() && unit_path().exists() && systemctl(&["is-enabled", "--quiet", UNIT])
}

pub fn set_start_at_login(on: bool) -> Result<()> {
    if test_profile() {
        bail!("not in a test profile");
    }
    if on {
        write_if_changed(&unit_path(), unit_text().as_bytes())?;
        systemctl(&["daemon-reload"]);
        if !systemctl(&["enable", UNIT]) {
            bail!("systemctl --user enable {UNIT} failed");
        }
    } else {
        systemctl(&["disable", UNIT]);
    }
    Ok(())
}

// ---- The shortcut --------------------------------------------------------------

const BIND_START: &str = "-- copper:";
const BIND_END: &str = "-- copper end";

fn bindings_path() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("hypr/bindings.lua")
}

fn bind_block() -> String {
    format!(
        "{BIND_START} open and close Copper (written by Copper)\no.bind(\"SUPER + ALT + M\", \"Copper\", \"{} toggle\")\n{BIND_END}\n",
        exe().display()
    )
}

/// The file without Copper's block, and whether it had one.
fn without_block(text: &str) -> (String, bool) {
    without_marked(text, BIND_START, BIND_END)
}

/// The file without the block between these marker lines, and whether it had one.
fn without_marked(text: &str, start: &str, end: &str) -> (String, bool) {
    let mut out = String::new();
    let mut inside = false;
    let mut found = false;
    for line in text.split_inclusive('\n') {
        let t = line.trim();
        if t.starts_with(start) {
            inside = true;
            found = true;
        } else if inside && t == end {
            inside = false;
        } else if !inside {
            out.push_str(line);
        }
    }
    (out, found)
}

/// Super+Alt+M runs this Copper.
pub fn has_shortcut() -> bool {
    std::fs::read_to_string(bindings_path()).is_ok_and(|t| t.contains(&bind_block()))
}

/// Can the shortcut be added: Omarchy's Lua bindings file, and the keys free.
pub fn shortcut_possible() -> bool {
    let Ok(text) = std::fs::read_to_string(bindings_path()) else { return false };
    !without_block(&text).0.contains("\"SUPER + ALT + M\"")
}

pub fn add_shortcut() -> Result<()> {
    let path = bindings_path();
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let (rest, _) = without_block(&text);
    if rest.contains("\"SUPER + ALT + M\"") {
        bail!("Super+Alt+M is already bound in {}", path.display());
    }
    let mut new = rest;
    if !new.ends_with('\n') {
        new.push('\n');
    }
    new.push_str(&bind_block());
    std::fs::write(path.with_extension("lua.copper-backup"), &text)?;
    std::fs::write(&path, new)?;
    reload_hyprland(&path, &text)
}

/// Hyprland reloads on save; check it took the file, else put the old one back.
fn reload_hyprland(path: &Path, old: &str) -> Result<()> {
    if test_profile() {
        return Ok(());
    }
    let _ = Command::new("hyprctl").arg("reload").stdout(Stdio::null()).status();
    let errors = Command::new("hyprctl").arg("configerrors").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default();
    if !errors.is_empty() && !errors.starts_with("no errors") {
        std::fs::write(path, old)?;
        let _ = Command::new("hyprctl").arg("reload").stdout(Stdio::null()).status();
        bail!("Hyprland did not take the binding: {errors}");
    }
    Ok(())
}

// ---- The tray icon in the Omarchy bar -----------------------------------------

/// The tray widget's id in the bar, and the id our icon has there.
const TRAY_WIDGET: &str = "omarchy.tray";
const TRAY_ID: &str = "copper";

fn shell_path() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("omarchy/shell.json")
}

/// The first object `{ "id": "omarchy.tray", … }` in the shell's config.
fn tray_entry(v: &mut serde_json::Value) -> Option<&mut serde_json::Map<String, serde_json::Value>> {
    match v {
        serde_json::Value::Object(m) => {
            if m.get("id").and_then(|i| i.as_str()) == Some(TRAY_WIDGET) {
                return Some(m);
            }
            m.values_mut().find_map(tray_entry)
        }
        serde_json::Value::Array(a) => a.iter_mut().find_map(tray_entry),
        _ => None,
    }
}

fn with_tray_entry<R>(v: &mut serde_json::Value, f: impl FnOnce(&mut serde_json::Map<String, serde_json::Value>) -> R) -> Option<R> {
    tray_entry(v).map(f)
}

fn read_shell() -> Option<serde_json::Value> {
    serde_json::from_str(&std::fs::read_to_string(shell_path()).ok()?).ok()
}

/// The Omarchy bar has a tray widget (else there is nothing to pin into).
pub fn bar_has_tray() -> bool {
    read_shell().is_some_and(|mut v| with_tray_entry(&mut v, |_| ()).is_some())
}

pub fn pinned_in_bar() -> bool {
    read_shell().is_some_and(|mut v| {
        with_tray_entry(&mut v, |m| m.get("pinned").and_then(|p| p.as_array()).is_some_and(|p| p.iter().any(|i| i == TRAY_ID))).unwrap_or(false)
    })
}

/// Pin the icon in the bar's tray (else it waits in the tray's drawer). The shell
/// reloads its config on save.
pub fn pin_in_bar() -> Result<()> {
    let path = shell_path();
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut v: serde_json::Value = serde_json::from_str(&text).context("shell.json is not plain JSON")?;
    with_tray_entry(&mut v, |m| {
        let pinned = m.entry("pinned").or_insert_with(|| serde_json::json!([]));
        if let Some(a) = pinned.as_array_mut() {
            if !a.iter().any(|i| i == TRAY_ID) {
                a.push(TRAY_ID.into());
            }
        }
        if let Some(h) = m.get_mut("hidden").and_then(|h| h.as_array_mut()) {
            h.retain(|i| i != TRAY_ID);
        }
    })
    .context("the bar has no tray widget")?;
    std::fs::write(path.with_extension("json.copper-backup"), &text)?;
    std::fs::write(&path, serde_json::to_string_pretty(&v)? + "\n")?;
    Ok(())
}

// ---- From Joma (the name before 0.6) ------------------------------------------------

/// Move what Joma left on this desktop to Copper's names, once: its config, cache and
/// data folders, the launcher entry, the login unit, the Super+Alt+M block and the tray
/// pin. Left alone while a Joma still runs (its socket answers). A test profile moves its
/// own folders and files, never the user's systemd units.
pub fn migrate_from_joma() {
    if let Some(run) = std::env::var_os("XDG_RUNTIME_DIR").filter(|_| !test_profile()) {
        if std::os::unix::net::UnixStream::connect(PathBuf::from(run).join("joma.sock")).is_ok() {
            return;
        }
    }
    for (var, fallback) in [("XDG_CONFIG_HOME", ".config"), ("XDG_CACHE_HOME", ".cache"), ("XDG_DATA_HOME", ".local/share")] {
        let base = xdg(var, fallback);
        let (old, new) = (base.join("joma"), base.join("copper"));
        if old.is_dir() && !new.exists() {
            match std::fs::rename(&old, &new) {
                Ok(()) => tracing::info!("moved {} to {}", old.display(), new.display()),
                Err(e) => tracing::warn!("moving {}: {e}", old.display()),
            }
        }
    }
    let data = xdg("XDG_DATA_HOME", ".local/share");
    let mut gone = std::fs::remove_file(data.join("applications/joma.desktop")).is_ok();
    for (path, _) in ICONS {
        gone |= std::fs::remove_file(data.join("icons/hicolor").join(path.replace("copper", "joma"))).is_ok();
    }
    if gone {
        let _ = Command::new("gtk-update-icon-cache").arg("-q").arg(data.join("icons/hicolor")).stderr(Stdio::null()).status();
    }
    let old_unit = unit_path().with_file_name("joma.service");
    if !test_profile() && old_unit.exists() {
        let enabled = systemctl(&["is-enabled", "--quiet", "joma.service"]);
        systemctl(&["disable", "joma.service"]);
        let _ = std::fs::remove_file(&old_unit);
        systemctl(&["daemon-reload"]);
        if enabled {
            if let Err(e) = set_start_at_login(true) {
                tracing::warn!("start at login: {e:#}");
            }
        }
    }
    if let Ok(text) = std::fs::read_to_string(bindings_path()) {
        let (rest, had) = without_marked(&text, "-- joma:", "-- joma end");
        if had {
            let mut new = without_block(&rest).0;
            if !new.ends_with('\n') {
                new.push('\n');
            }
            new.push_str(&bind_block());
            if std::fs::write(bindings_path(), &new).is_ok() {
                if let Err(e) = reload_hyprland(&bindings_path(), &text) {
                    tracing::warn!("shortcut: {e:#}");
                }
            }
        }
    }
    if let Some(mut v) = read_shell() {
        let renamed = with_tray_entry(&mut v, |m| {
            let mut any = false;
            for key in ["pinned", "hidden"] {
                if let Some(a) = m.get_mut(key).and_then(|a| a.as_array_mut()) {
                    for i in a.iter_mut().filter(|i| *i == "joma") {
                        *i = TRAY_ID.into();
                        any = true;
                    }
                }
            }
            any
        });
        if renamed == Some(true) {
            if let Ok(text) = serde_json::to_string_pretty(&v) {
                let _ = std::fs::write(shell_path(), text + "\n");
            }
        }
    }
}

/// Pieces written by an earlier Copper that name another binary: point them at this one.
pub fn refresh() {
    if let Err(e) = ensure_launcher() {
        tracing::warn!("launcher: {e:#}");
    }
    if !test_profile() && unit_path().exists() && std::fs::read_to_string(unit_path()).is_ok_and(|t| t != unit_text()) {
        let _ = write_if_changed(&unit_path(), unit_text().as_bytes());
        systemctl(&["daemon-reload"]);
    }
    if let Ok(text) = std::fs::read_to_string(bindings_path()) {
        let (rest, had) = without_block(&text);
        if had && !text.contains(&bind_block()) && !rest.contains("\"SUPER + ALT + M\"") {
            let mut new = rest;
            if !new.ends_with('\n') {
                new.push('\n');
            }
            new.push_str(&bind_block());
            if std::fs::write(bindings_path(), &new).is_ok() {
                if let Err(e) = reload_hyprland(&bindings_path(), &text) {
                    tracing::warn!("shortcut: {e:#}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tests here change the process's environment: one at a time.
    static ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn moves_what_joma_left() {
        let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("copper-migrate-{}", std::process::id()));
        let (cfg, data) = (dir.join("config"), dir.join("data"));
        for d in [cfg.join("joma"), cfg.join("omarchy"), cfg.join("hypr"), data.join("applications")] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::env::set_var("COPPER_PROFILE", &dir);
        std::env::set_var("XDG_CONFIG_HOME", &cfg);
        std::env::set_var("XDG_DATA_HOME", &data);
        std::env::set_var("XDG_CACHE_HOME", dir.join("cache"));
        std::fs::write(cfg.join("joma/quick.toml"), "x = 1\n").unwrap();
        std::fs::write(data.join("applications/joma.desktop"), "old").unwrap();
        std::fs::write(cfg.join("omarchy/shell.json"), r#"{"bar":{"right":[{"id":"omarchy.tray","pinned":["x","joma"]}]}}"#).unwrap();
        std::fs::write(cfg.join("hypr/bindings.lua"), "a\n-- joma: open and close Joma\no.bind(\"SUPER + ALT + M\", \"Joma\", \"/x/joma toggle\")\n-- joma end\nb\n").unwrap();
        migrate_from_joma();
        assert_eq!(std::fs::read_to_string(cfg.join("copper/quick.toml")).unwrap(), "x = 1\n");
        assert!(!cfg.join("joma").exists() && !data.join("applications/joma.desktop").exists());
        assert!(pinned_in_bar());
        let binds = std::fs::read_to_string(cfg.join("hypr/bindings.lua")).unwrap();
        assert!(!binds.contains("-- joma") && has_shortcut() && binds.starts_with("a\nb\n"), "{binds}");
        // Done once: a second start changes nothing.
        migrate_from_joma();
        assert_eq!(std::fs::read_to_string(cfg.join("hypr/bindings.lua")).unwrap(), binds);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Pinning and the shortcut on a made-up HOME (a test profile, so Hyprland is left
    /// alone).
    #[test]
    fn pins_and_binds_in_the_config_files() {
        let _env = ENV.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("copper-setup-{}", std::process::id()));
        let cfg = dir.join("config");
        std::fs::create_dir_all(cfg.join("omarchy")).unwrap();
        std::fs::create_dir_all(cfg.join("hypr")).unwrap();
        std::env::set_var("COPPER_PROFILE", &dir);
        std::env::set_var("XDG_CONFIG_HOME", &cfg);
        std::fs::write(cfg.join("omarchy/shell.json"), r#"{"bar":{"right":[{"id":"omarchy.tray","pinned":["x"],"hidden":["copper"]},{"id":"z","a":1}]}}"#).unwrap();
        std::fs::write(cfg.join("hypr/bindings.lua"), "o.bind(\"SUPER + W\", \"Close\", \"x\")\n-- copper: old\no.bind(\"SUPER + ALT + M\", \"old\", \"y\")\n-- copper end\n").unwrap();
        assert!(bar_has_tray() && !pinned_in_bar());
        pin_in_bar().unwrap();
        assert!(pinned_in_bar());
        let shell = std::fs::read_to_string(cfg.join("omarchy/shell.json")).unwrap();
        assert!(shell.find("omarchy.tray").unwrap() < shell.find("\"z\"").unwrap(), "key order kept: {shell}");
        assert!(!shell.contains("\"hidden\": [\n            \"copper\""));
        assert!(shortcut_possible() && !has_shortcut());
        add_shortcut().unwrap();
        assert!(has_shortcut());
        let binds = std::fs::read_to_string(cfg.join("hypr/bindings.lua")).unwrap();
        assert_eq!(binds.matches("SUPER + ALT + M").count(), 1);
        assert!(binds.starts_with("o.bind(\"SUPER + W\""));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_binding_block_is_replaced_not_repeated() {
        let old = "a\n-- copper: quick messages (development; not in omatwin)\no.bind(\"SUPER + ALT + M\", \"x\", \"y\")\n-- copper end\nb\n";
        let (rest, found) = without_block(old);
        assert!(found);
        assert_eq!(rest, "a\nb\n");
        assert!(!rest.contains("SUPER + ALT + M"));
    }

    #[test]
    fn finds_the_tray_entry_anywhere() {
        let mut v = serde_json::json!({"bar": {"layout": {"right": [{"id": "omarchy.clock"}, {"id": "omarchy.tray", "pinned": ["Signal_status_icon_1"]}]}}});
        assert_eq!(with_tray_entry(&mut v, |m| m["pinned"].as_array().unwrap().len()), Some(1));
        let mut none = serde_json::json!({"bar": {}});
        assert_eq!(with_tray_entry(&mut none, |_| ()), None);
    }
}
