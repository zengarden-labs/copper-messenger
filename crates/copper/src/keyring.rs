//! The system keyring (`copper_platform::secrets`: Secret Service on Linux, the Keychain on
//! macOS): only for automatic backups (D-24 question 4, user 2026-11-28: optional, off by
//! default). Turning automatic backups on stores the backup password and the GitHub App's
//! refresh token; turning them off deletes both. A test profile never touches the real
//! keyring: it keeps the entries in private files under its own folder.

use std::io::Write;

use anyhow::Result;

use copper_platform::secrets;

pub const PASSWORD: &str = "backup-password";
pub const REFRESH: &str = "github-refresh";

const SERVICE: &str = "copper-messenger";

/// A test profile's stand-in for the keyring.
fn test_file(kind: &str) -> Option<std::path::PathBuf> {
    std::env::var_os("COPPER_PROFILE").map(|p| std::path::PathBuf::from(p).join("keyring").join(kind))
}

pub fn available() -> bool {
    test_file("x").is_some() || secrets::available()
}

pub fn store(kind: &str, secret: &str) -> Result<()> {
    if let Some(f) = test_file(kind) {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::create_dir_all(f.parent().expect("has a parent"))?;
        let _ = std::fs::remove_file(&f);
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&f)?.write_all(secret.as_bytes())?;
        return Ok(());
    }
    secrets::store(SERVICE, kind, secret)
}

pub fn lookup(kind: &str) -> Option<String> {
    if let Some(f) = test_file(kind) {
        return std::fs::read_to_string(f).ok().filter(|s| !s.is_empty());
    }
    secrets::lookup(SERVICE, kind)
}

pub fn clear(kind: &str) {
    if let Some(f) = test_file(kind) {
        let _ = std::fs::remove_file(f);
        return;
    }
    secrets::clear(SERVICE, kind)
}
