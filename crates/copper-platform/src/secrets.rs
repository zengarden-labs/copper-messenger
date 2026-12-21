//! The system keyring (Linux: Secret Service through `secret-tool`, the secret on its stdin;
//! macOS: the login Keychain). One secret per `(service, kind)`.

use anyhow::Result;

use crate::imp;

/// Is there a keyring to use?
pub fn available() -> bool {
    imp::secrets::available()
}

pub fn store(service: &str, kind: &str, secret: &str) -> Result<()> {
    imp::secrets::store(service, kind, secret)
}

pub fn lookup(service: &str, kind: &str) -> Option<String> {
    imp::secrets::lookup(service, kind)
}

pub fn clear(service: &str, kind: &str) {
    imp::secrets::clear(service, kind)
}
