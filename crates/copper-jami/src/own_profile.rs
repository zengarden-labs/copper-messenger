//! The newest edit of an account's own profile wins on all its devices.
//!
//! libjami passes an account's profile between its devices and takes another device's copy
//! when that file is newer *on disk*: a device that just received an old copy writes it with
//! a fresh date and sends it on as the newest, so an old picture came back after a restart
//! (Diego, 2026-12-17). Copper writes the time of each edit in the profile
//! (`X-COPPER-EDITED`, seconds), keeps the copy it accepted (`<account>/copper-profile.vcf`)
//! and, when a copy with an older edit time (or none) arrives, puts its own back and sends it
//! again. A profile changed by another Jami client (no time) loses against a Copper edit.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

const STAMP: &str = "X-COPPER-EDITED";
const KEPT: &str = "copper-profile.vcf";

/// Accounts whose profile Copper is changing now, with the time of the edit.
static EDITING: Mutex<Vec<(String, u64)>> = Mutex::new(Vec::new());

/// Before Copper's `updateProfile`: the profile libjami writes gets this edit's time.
pub(crate) fn editing(account: &str) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut e = EDITING.lock().unwrap_or_else(|p| p.into_inner());
    e.retain(|(a, _)| a != account);
    e.push((account.to_owned(), now));
}

/// After the call: forget the edit (libjami may have refused it).
pub(crate) fn edited(account: &str) {
    EDITING.lock().unwrap_or_else(|p| p.into_inner()).retain(|(a, _)| a != account);
}

/// The edit time in a vCard.
pub fn stamp(vcf: &str) -> Option<u64> {
    vcf.lines().find_map(|l| l.strip_prefix(STAMP)?.strip_prefix(':')?.trim().parse().ok())
}

/// The vCard with this edit time (in place of any other).
pub fn with_stamp(vcf: &str, t: u64) -> String {
    let mut out = String::with_capacity(vcf.len() + 32);
    for l in vcf.split_inclusive('\n') {
        if l.starts_with(STAMP) {
            continue;
        }
        if l.trim_end() == "END:VCARD" {
            out.push_str(&format!("{STAMP}:{t}\r\n"));
        }
        out.push_str(l);
    }
    out
}

/// Whether to put `kept` back in place of `incoming`.
pub fn stale(incoming: &str, kept: &str) -> bool {
    match (stamp(incoming), stamp(kept)) {
        (_, None) => false,
        (None, Some(_)) => incoming != kept,
        (Some(i), Some(k)) => i < k,
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    match (std::fs::metadata(a), std::fs::metadata(b)) {
        (Ok(a), Ok(b)) => a.dev() == b.dev() && a.ino() == b.ino(),
        _ => false,
    }
}

/// A `ProfileReceived` signal (`path`: the vCard libjami wrote). Runs on libjami's thread,
/// before `updateProfile` sends the profile on: only files here; a restore runs apart.
pub(crate) fn on_profile(account: &str, path: &str) {
    let path = PathBuf::from(path);
    // Our edit: libjami passes `<account>/profile.vcf`.
    let edit = EDITING.lock().unwrap_or_else(|p| p.into_inner()).iter().find(|(a, _)| a == account).map(|(_, t)| *t);
    if let Some(t) = edit.filter(|_| path.file_name().is_some_and(|n| n == "profile.vcf")) {
        edited(account);
        let Some(dir) = path.parent() else { return };
        if let Ok(vcf) = std::fs::read_to_string(&path) {
            let vcf = with_stamp(&vcf, t);
            if std::fs::write(&path, &vcf).is_ok() {
                let _ = std::fs::write(dir.join(KEPT), &vcf);
            }
        }
        return;
    }
    // Received (`<account>/profiles/<base64 uri>.vcf`): ours when the account's profile.vcf
    // is a link to it.
    let Some(dir) = path.parent().filter(|p| p.file_name().is_some_and(|n| n == "profiles")).and_then(Path::parent) else {
        return;
    };
    let own = dir.join("profile.vcf");
    if !same_file(&own, &path) {
        return;
    }
    let Ok(incoming) = std::fs::read_to_string(&path) else { return };
    match std::fs::read_to_string(dir.join(KEPT)) {
        Ok(kept) if stale(&incoming, &kept) => {
            tracing::info!(account, "an older copy of our profile arrived: putting the newest edit back");
            let account = account.to_owned();
            std::thread::spawn(move || {
                if std::fs::write(&own, &kept).is_ok() {
                    let name = kept.lines().find_map(|l| l.strip_prefix("FN")?.split_once(':').map(|(_, v)| v.to_owned()));
                    // libjami saves it again (a new date) and sends it to contacts and devices.
                    let _ = crate::call("updateProfile", serde_json::json!([account, name.unwrap_or_default(), "", "", "", 0]));
                }
            });
        }
        _ => {
            let _ = std::fs::write(dir.join(KEPT), &incoming);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const V: &str = "BEGIN:VCARD\r\nFN:a\r\nVERSION:2.1\r\nEND:VCARD\r\n";

    #[test]
    fn stamps_replace() {
        let s = with_stamp(&with_stamp(V, 5), 7);
        assert_eq!(stamp(&s), Some(7));
        assert_eq!(s.matches(STAMP).count(), 1);
        assert!(s.ends_with("X-COPPER-EDITED:7\r\nEND:VCARD\r\n"));
    }

    #[test]
    fn newest_edit_wins() {
        let (old, new) = (with_stamp(V, 5), with_stamp(V, 7));
        assert!(stale(&old, &new));
        assert!(!stale(&new, &old));
        assert!(!stale(&new, &new));
        // Another client's profile (no time) loses against an edit, wins against none.
        assert!(stale(V, &new));
        assert!(!stale(V, V));
        assert!(!stale(&new, V));
    }

    #[test]
    fn a_received_copy_is_judged_against_the_kept_one() {
        let dir = std::env::temp_dir().join(format!("copper-own-profile-{}", std::process::id()));
        let profiles = dir.join("profiles");
        std::fs::create_dir_all(&profiles).unwrap();
        let mine = profiles.join("bWU=.vcf");
        std::fs::write(&mine, with_stamp(V, 9)).unwrap();
        let _ = std::fs::remove_file(dir.join("profile.vcf"));
        std::os::unix::fs::symlink(&mine, dir.join("profile.vcf")).unwrap();
        // First copy: kept.
        on_profile("acc", mine.to_str().unwrap());
        assert_eq!(stamp(&std::fs::read_to_string(dir.join(KEPT)).unwrap()), Some(9));
        // A newer one: kept in its place.
        std::fs::write(&mine, with_stamp(V, 12)).unwrap();
        on_profile("acc", mine.to_str().unwrap());
        assert_eq!(stamp(&std::fs::read_to_string(dir.join(KEPT)).unwrap()), Some(12));
        // A contact's profile is not ours.
        let other = profiles.join("b3RoZXI=.vcf");
        std::fs::write(&other, V).unwrap();
        on_profile("acc", other.to_str().unwrap());
        assert_eq!(stamp(&std::fs::read_to_string(dir.join(KEPT)).unwrap()), Some(12));
        // Our edit: libjami passes profile.vcf, which gets the edit's time.
        editing("acc");
        on_profile("acc", dir.join("profile.vcf").to_str().unwrap());
        let t = stamp(&std::fs::read_to_string(&mine).unwrap()).unwrap();
        assert!(t > 12);
        assert_eq!(stamp(&std::fs::read_to_string(dir.join(KEPT)).unwrap()), Some(t));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
