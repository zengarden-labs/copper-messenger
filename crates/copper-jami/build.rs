fn main() {
    println!("cargo:rerun-if-changed=shim/jami_shim.cpp");
    println!("cargo:rerun-if-changed=shim/mobile.cpp");
    println!("cargo:rerun-if-changed=shim/audio.cpp");
    println!("cargo:rerun-if-changed=shim/android_video.cpp");
    println!("cargo:rerun-if-changed=shim/ios_video.cpp");
    println!("cargo:rerun-if-env-changed=COPPER_JAMI_STATIC");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let mobile = os == "android" || os == "ios";
    if mobile {
        // A phone's libjami as static libraries (`android/build.sh libs`, `ios/build.sh
        // libs`): <dir>/lib/*.a and <dir>/include/{jami,json,libavutil}.
        let dir = std::env::var("COPPER_JAMI_STATIC").unwrap_or_else(|_| {
            panic!("COPPER_JAMI_STATIC: set it to libjami's static build for {os} (android/build.sh libs)")
        });
        static_jami(&dir, &os);
    } else if os == "macos" {
        // macOS has no libjami package: Copper's own, as the phones (macos/build.sh).
        match std::env::var("COPPER_JAMI_STATIC") {
            Ok(dir) => static_jami(&dir, &os),
            Err(_) => println!("cargo:warning=COPPER_JAMI_STATIC is not set (macos/build.sh prints it): the shim is left out"),
        }
    } else if std::path::Path::new("/usr/include/jami/jami.h").exists() {
        system_jami();
    } else {
        // A machine without libjami can still check the crates (mobile/tools/build.sh
        // bridge runs the codegen on the build machine); linking a program fails.
        println!("cargo:warning=no libjami here (/usr/include/jami): the shim is left out");
    }
}

/// The system's libjami (Arch's jami-daemon). jami.pc lists private requirements Arch
/// does not ship .pc files for, so the paths are given directly.
fn system_jami() {
    cc::Build::new()
        .cpp(true)
        .std("c++20")
        .file("shim/jami_shim.cpp")
        .include("/usr/include/jami")
        .warnings(false)
        .compile("copper_jami_shim");
    println!("cargo:rustc-link-lib=dylib=jami");
    println!("cargo:rustc-link-lib=dylib=jsoncpp");
    println!("cargo:rustc-link-lib=dylib=avutil");
    println!("cargo:rustc-link-lib=dylib=stdc++");
}

fn static_jami(dir: &str, os: &str) {
    let lib = format!("{dir}/lib");
    let mut b = cc::Build::new();
    b.cpp(true)
        .std("c++20")
        .file("shim/jami_shim.cpp")
        .include(format!("{dir}/include/jami"))
        .include(format!("{dir}/include"))
        // The phones' libjami is newer than Arch's: exposed services are "shared" there.
        .define("COPPER_JAMI_SHARED_SERVICES", None)
        .warnings(false);
    if os == "android" || os == "ios" {
        // The phones' paths, audio and camera come from the app (a desktop's libjami finds
        // its folders, sound and cameras itself).
        b.file("shim/mobile.cpp").file("shim/audio.cpp");
    }
    if os == "android" {
        // The camera and decoded video through Video.kt (JNI).
        b.file("shim/android_video.cpp");
        // libjami's archives were built against the NDK's libc++; linked statically, so
        // the app needs no libc++_shared.so of its own.
        b.cpp_link_stdlib("c++_static");
    } else if os == "ios" {
        // The camera, run by the app (AppDelegate.swift).
        b.file("shim/ios_video.cpp");
    }
    b.compile("copper_jami_shim");
    // On iOS the Rust library is a static archive the app's Swift package links together
    // with libjami's archives (mobile/plugins/copper_native, as ios/app/Package.swift does):
    // bundling them here would put a second copy in the app.
    if os == "ios" {
        return;
    }
    println!("cargo:rustc-link-search=native={lib}");
    let mut names: Vec<String> = std::fs::read_dir(&lib)
        .unwrap_or_else(|e| panic!("{lib}: {e}"))
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter_map(|n| Some(n.strip_prefix("lib")?.strip_suffix(".a")?.to_owned()))
        .collect();
    names.sort();
    // A rebuilt libjami relinks the app: Cargo does not watch native libraries itself, and
    // the phone kept the old libjami after android/build.sh libs (2026-12-14).
    for n in &names {
        println!("cargo:rerun-if-changed={lib}/lib{n}.a");
    }
    // libjami-core first; LLD resolves archives in any order after that.
    names.retain(|n| n != "jami-core");
    println!("cargo:rustc-link-lib=static=jami-core");
    for n in names {
        println!("cargo:rustc-link-lib=static={n}");
    }
    if os == "android" {
        println!("cargo:rustc-link-lib=dylib=c++abi");
        for l in ["android", "log", "GLESv2", "EGL", "dl", "mediandk", "aaudio", "m"] {
            println!("cargo:rustc-link-lib=dylib={l}");
        }
    }
    if os == "macos" {
        // What libjami, FFmpeg, PJSIP and GnuTLS use of the system (the Jami app's list).
        for f in [
            "AVFoundation", "AppKit", "AudioToolbox", "AudioUnit", "CoreAudio", "CoreFoundation", "CoreMedia",
            "CoreServices", "CoreVideo", "Foundation", "IOKit", "IOSurface", "Metal", "Security",
            "SystemConfiguration", "VideoToolbox", "CoreImage", "OpenGL", "ScreenCaptureKit", "CoreGraphics",
        ] {
            println!("cargo:rustc-link-lib=framework={f}");
        }
        for l in ["c++", "iconv", "resolv", "bz2"] {
            println!("cargo:rustc-link-lib=dylib={l}");
        }
    }
}
