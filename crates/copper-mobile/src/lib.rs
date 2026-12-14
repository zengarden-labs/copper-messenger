//! The Flutter app's Rust side (D-29): `api` is what Dart calls, through the code
//! flutter_rust_bridge generates (`frb_generated.rs`, by `mobile/tools/bridge.sh`).
pub mod api;
mod frb_generated;

/// Android: Kotlin's `System.loadLibrary("copper_mobile")` (CopperApplication) lets the
/// camera and video code in copper-jami's shim (`android_video.cpp`) find Video.kt and
/// register its natives. A Rust cdylib exports only Rust's own symbols, so this one
/// forwards.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn JNI_OnLoad(vm: *mut std::ffi::c_void, _reserved: *mut std::ffi::c_void) -> i32 {
    extern "C" {
        fn copper_android_jni_onload(vm: *mut std::ffi::c_void) -> i32;
    }
    // SAFETY: the JavaVM the runtime passes, kept for the life of the process.
    unsafe { copper_android_jni_onload(vm) }
}
