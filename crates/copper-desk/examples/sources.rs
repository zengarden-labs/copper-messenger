//! Linux only (Wayland and Hyprland): the example is `linux/sources.rs`.
#[cfg(target_os = "linux")]
include!("linux/sources.rs");

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("this example needs Linux (Wayland and Hyprland)");
}
