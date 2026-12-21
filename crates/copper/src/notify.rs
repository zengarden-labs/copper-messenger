//! Pictures for desktop notifications (user, 2026-12-03): a person's picture with Copper's
//! logo small in a corner; Copper's logo alone for @copper and for Copper itself. Made once
//! into `$XDG_CACHE_HOME/copper/notify/` and made again when the picture changes.

use std::path::{Path, PathBuf};

use image::{imageops, Rgba, RgbaImage};

const SIDE: u32 = 128;
const LOGO: &[u8] = include_bytes!("../../../assets/icon/copper-256.png");

fn dir() -> PathBuf {
    copper_platform::dirs::cache()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("copper/notify")
}

/// Copper's logo on black, `side` pixels.
fn logo(side: u32) -> Option<RgbaImage> {
    let l = image::load_from_memory(LOGO).ok()?.resize_exact(side, side, imageops::FilterType::Lanczos3).to_rgba8();
    let mut bg = RgbaImage::from_pixel(side, side, Rgba([0, 0, 0, 255]));
    imageops::overlay(&mut bg, &l, 0, 0);
    Some(bg)
}

/// Copper's logo, for @copper and Copper's own notices.
pub fn copper_icon() -> Option<PathBuf> {
    let path = dir().join("copper.png");
    if !path.is_file() {
        std::fs::create_dir_all(dir()).ok()?;
        logo(SIDE)?.save(&path).ok()?;
    }
    Some(path)
}

/// A colour for someone without a picture, from their URI.
fn color(key: &str) -> Rgba<u8> {
    const P: [[u8; 3]; 6] = [[0x7a, 0xa2, 0xf7], [0x8f, 0xbf, 0x6a], [0xe6, 0xc3, 0x5c], [0xe0, 0x67, 0x5a], [0xb1, 0x93, 0xf7], [0x5f, 0xc4, 0xc0]];
    let h = key.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
    let c = P[h as usize % P.len()];
    Rgba([c[0], c[1], c[2], 255])
}

/// Someone's picture (or their colour) with Copper's logo in the bottom right corner.
pub fn person_icon(uri: &str, picture: Option<&Path>, _name: &str) -> Option<PathBuf> {
    let stamp = picture.and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let safe: String = uri.chars().filter(|c| c.is_ascii_alphanumeric()).take(40).collect();
    let path = dir().join(format!("{safe}-{stamp}.png"));
    if path.is_file() {
        return Some(path);
    }
    std::fs::create_dir_all(dir()).ok()?;
    let mut base = match picture.and_then(|p| image::open(p).ok()) {
        Some(img) => img.resize_to_fill(SIDE, SIDE, imageops::FilterType::Lanczos3).to_rgba8(),
        None => RgbaImage::from_pixel(SIDE, SIDE, color(uri)),
    };
    let side = SIDE * 3 / 8;
    if let Some(l) = logo(side) {
        // A thin dark rim so the logo reads on any picture.
        let rim = RgbaImage::from_pixel(side + 4, side + 4, Rgba([0, 0, 0, 255]));
        let at = (SIDE - side - 6) as i64;
        imageops::overlay(&mut base, &rim, at - 2, at - 2);
        imageops::overlay(&mut base, &l, at, at);
    }
    base.save(&path).ok()?;
    // Older versions of this person's icon go.
    if let Ok(rd) = std::fs::read_dir(dir()) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with(&format!("{safe}-")) && e.path() != path {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    #[test]
    fn makes_the_icons() {
        let tmp = std::env::temp_dir().join(format!("copper-notify-{}", std::process::id()));
        std::env::set_var("XDG_CACHE_HOME", &tmp);
        let j = super::copper_icon().unwrap();
        assert!(j.is_file());
        let p = super::person_icon("abcdef", None, "Teo").unwrap();
        let img = image::open(&p).unwrap();
        assert_eq!((img.width(), img.height()), (128, 128));
        if let Some(out) = std::env::var_os("COPPER_NOTIFY_SAMPLE") {
            let pic = std::path::PathBuf::from(&out).join("face.png");
            let p = super::person_icon("abcdef1", Some(&pic), "Teo").unwrap();
            std::fs::copy(p, std::path::PathBuf::from(&out).join("badge.png")).unwrap();
            std::fs::copy(super::copper_icon().unwrap(), std::path::PathBuf::from(&out).join("copper.png")).unwrap();
        }
        let _ = std::fs::remove_dir_all(tmp);
    }
}
