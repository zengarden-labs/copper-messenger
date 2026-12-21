//! Linux only (Wayland and Hyprland): the example is `linux/pointer.rs`.
#[cfg(target_os = "linux")]
include!("linux/pointer.rs");

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("this example needs Linux (Wayland and Hyprland)");
}
