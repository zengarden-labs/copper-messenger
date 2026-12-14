#!/usr/bin/env bash
# Build libjami for copper on iOS (arm64 iPhoneOS devices) on Linux, into $COPPER_IOS_BUILD
# (default ~/builds/copper-ios), never inside the repository. No Mac: clang and LLVM's
# tools, xtool's iPhoneOS SDK and xtool's ld64.lld, with ios/tools standing in for
# Xcode's commands, so Jami's own iOS recipe runs as on a Mac. Steps:
#   1. tools:   the SDK and linker in place, the stand-ins in $OUT/bin;
#   2. fetch:   the daemon pinned in android/jami.env (the same as Android's) into $OUT/src;
#   3. contrib: Jami's contribs (FFmpeg, GnuTLS, PJSIP, OpenDHT, dhtnet, …), patched;
#   4. daemon:  libjami (CMake, static, no D-Bus, no plugins);
#   5. libs:    $OUT/jami/{lib,include}: debug info stripped, duplicate objects dropped
#               (the app links with -all_load, see "libs" below), for ios/app.
# Usage: ios/build.sh [tools|fetch|contrib|daemon|libs] (default: all of them).
# The SDK and linker come from xtool (`xtool setup` puts them in ~/.config/swiftpm):
# COPPER_IOS_SDK=<iPhoneOS.sdk> and COPPER_IOS_LD=<ld64.lld> point elsewhere (the build
# machine of scripts/remote-build.sh gets copies).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(dirname "$HERE")"
# shellcheck source=../android/jami.env
source "$REPO/android/jami.env"
OUT="${COPPER_IOS_BUILD:-$HOME/builds/copper-ios}"
case "$OUT" in "$REPO"/*) echo "refusing to build inside the repository: $OUT" >&2; exit 1 ;; esac
XTOOL="$HOME/.config/swiftpm/swift-sdks/darwin.artifactbundle"
SDK_IN="${COPPER_IOS_SDK:-$XTOOL/Developer/Platforms/iPhoneOS.platform/Developer/SDKs/iPhoneOS.sdk}"
LD_IN="${COPPER_IOS_LD:-$XTOOL/toolset/bin/orig/ld64.lld}"
DAEMON="$OUT/src/jami-daemon"
NATIVE="$DAEMON/contrib/native-ios"
PREFIX="$DAEMON/contrib/aarch64-apple-darwin_ios"
JOBS="${JOBS:-$(nproc)}"
STEP="${1:-all}"

export COPPER_IOS_ROOT="$OUT" MIN_IOS_VERSION=15.0 BUILDFORIOS=1 IOS_TARGET_PLATFORM=iPhoneOS
export PATH="$OUT/bin:$HOME/.cargo/bin:$PATH"
PLATFORM="$OUT/xcode/Developer/Platforms/iPhoneOS.platform"
export SDKROOT="$PLATFORM/Developer/SDKs/iPhoneOS.sdk"
export DEVPATH="$PLATFORM/Developer" MIN_IOS="-miphoneos-version-min=$MIN_IOS_VERSION"
export CC="xcrun -sdk iphoneos clang" CXX="xcrun -sdk iphoneos clang++"
# yffi (Rust) links its build through the iOS clang, not the host's cc.
export CARGO_TARGET_AARCH64_APPLE_IOS_LINKER="$OUT/bin/ios-clang"
# The host's pkg-config files must stay out of the cross build.
export PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"

tools() {
    local missing=()
    for t in clang clang++ llvm-ar llvm-ranlib llvm-strip llvm-nm llvm-lipo llvm-libtool-darwin \
        cmake ninja autoconf automake libtoolize autopoint pkg-config python3 rustup; do
        command -v "$t" >/dev/null || missing+=("$t")
    done
    if [ ${#missing[@]} -gt 0 ]; then
        echo "missing: ${missing[*]}" >&2
        echo "Ubuntu: sudo apt install clang lld llvm cmake ninja-build autoconf automake libtool autopoint m4 pkg-config nasm yasm" >&2
        echo "Rust: https://rustup.rs" >&2
        exit 1
    fi
    [ -d "$SDK_IN" ] || { echo "no iPhoneOS SDK at $SDK_IN: run xtool setup, or set COPPER_IOS_SDK" >&2; exit 1; }
    [ -x "$LD_IN" ] || { echo "no ld64.lld at $LD_IN: run xtool setup, or set COPPER_IOS_LD" >&2; exit 1; }
    rustup target list --installed | grep -qx aarch64-apple-ios || rustup target add aarch64-apple-ios
    mkdir -p "$OUT/bin" "$PLATFORM/Developer/SDKs" "$PLATFORM/Developer/usr/bin"
    # The SDK and linker are linked, not copied (the SDK is 300 MB).
    ln -sfn "$SDK_IN" "$PLATFORM/Developer/SDKs/iPhoneOS.sdk"
    ln -sfn "$LD_IN" "$OUT/bin/ld64.lld"
    # Ubuntu's LLVM linker cannot read this SDK's .tbd files (arm64e.x1): xtool's can.
    install -m 755 "$HERE/tools/xcrun" "$OUT/bin/xcrun"
    printf '#!/bin/sh\necho "%s"\n' "$OUT/xcode/Developer" > "$OUT/bin/xcode-select"
    printf '#!/bin/sh\necho %s\n' "$MIN_IOS_VERSION" > "$OUT/bin/sw_vers"
    printf '#!/bin/sh\nexec llvm-lipo "$@"\n' > "$OUT/bin/lipo"
    for t in clang clang++ cc c++ as; do
        printf '#!/bin/sh\nexec "%s" %s "$@"\n' "$OUT/bin/xcrun" "$t" > "$OUT/bin/ios-$t"
    done
    # PJSIP calls Apple's libtool by its path in the platform folder.
    ln -sfn "$(command -v llvm-libtool-darwin)" "$PLATFORM/Developer/usr/bin/libtool"
    chmod +x "$OUT/bin"/*
}

fetch() {
    if [ ! -d "$DAEMON/.git" ]; then
        mkdir -p "$(dirname "$DAEMON")"
        git clone --depth 1 --revision="$JAMI_DAEMON_REV" "$JAMI_DAEMON_URL" "$DAEMON"
    fi
    local have
    have="$(git -C "$DAEMON" rev-parse HEAD)"
    [ "$have" = "$JAMI_DAEMON_REV" ] || { echo "daemon at $have, jami.env pins $JAMI_DAEMON_REV: remove $DAEMON" >&2; exit 1; }
    # Patches go on a clean tree each time, so changing one takes effect.
    git -C "$DAEMON" checkout -q -- .
    # Its own patches, then libjami's for both phones (mobile/libjami-patches).
    for p in "$HERE"/patches/*.patch "$REPO"/mobile/libjami-patches/*.patch; do
        [ -e "$p" ] || continue
        patch -s -p1 --forward --no-backup-if-mismatch -d "$DAEMON" < "$p"
    done
}

contrib() {
    mkdir -p "$NATIVE"
    cd "$NATIVE"
    ../bootstrap --host=aarch64-apple-darwin_ios --disable-libav --disable-plugin \
        --disable-libarchive --enable-ffmpeg --prefix="$PREFIX"
    make fetch
    make toolchain.cmake
    # CMake's C++20 module scanner cannot run the two-word compiler (`xcrun clang++`);
    # no contrib uses modules.
    grep -q CMAKE_CXX_SCAN_FOR_MODULES toolchain.cmake \
        || echo "set(CMAKE_CXX_SCAN_FOR_MODULES OFF)" >> toolchain.cmake
    nice make -j"$JOBS"
}

daemon() {
    cmake -S "$DAEMON" -B "$OUT/build-daemon" -G Ninja \
        -DCMAKE_SYSTEM_NAME=iOS -DCMAKE_OSX_SYSROOT="$SDKROOT" -DCMAKE_OSX_ARCHITECTURES=arm64 \
        -DCMAKE_OSX_DEPLOYMENT_TARGET="$MIN_IOS_VERSION" \
        -DCMAKE_C_COMPILER="$OUT/bin/ios-clang" -DCMAKE_CXX_COMPILER="$OUT/bin/ios-clang++" \
        -DCMAKE_AR="$(command -v llvm-ar)" -DCMAKE_RANLIB="$(command -v llvm-ranlib)" \
        -DCMAKE_CXX_SCAN_FOR_MODULES=OFF \
        -DCMAKE_INSTALL_PREFIX="$OUT/install" \
        -DCMAKE_FIND_ROOT_PATH="$PREFIX" -DCMAKE_PREFIX_PATH="$PREFIX" \
        -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DJAMI_DBUS=OFF -DJAMI_PLUGIN=OFF \
        -DBUILD_CONTRIB=OFF -DCMAKE_BUILD_TYPE="${COPPER_IOS_BUILD_TYPE:-Release}"
    nice cmake --build "$OUT/build-daemon" --parallel "$JOBS"
    cmake --install "$OUT/build-daemon"
}

libs() {
    local lib="$OUT/jami/lib"
    rm -rf "$OUT/jami"
    mkdir -p "$lib" "$OUT/jami/include"
    for f in "$OUT/install/lib/libjami-core.a" "$PREFIX"/lib/*.a; do
        llvm-strip -S -o "$lib/$(basename "$f")" "$f"
    done
    cp -r "$OUT/install/include/jami" "$OUT/jami/include/"
    # The headers the bridge uses besides libjami's: the desktop's shim
    # (crates/copper-jami/shim) needs jsoncpp and libavutil, the backup's key argon2, the
    # voice messages FFmpeg's decoding (an .ogg from the desktop becomes a .wav to play).
    cp -r "$PREFIX/include/json" "$PREFIX/include/libavutil" "$PREFIX/include/libavformat" \
        "$PREFIX/include/libavcodec" "$PREFIX/include/libswresample" "$PREFIX/include/argon2.h" \
        "$OUT/jami/include/"
    # SwiftPM links the app with -all_load, which takes every object of every library;
    # Apple's linker shrugs at a symbol defined twice, LLVM's does not. Dropped:
    # - libyrs.a (Rust): its C copies of compiler-rt (`<hash>-name.o`) clash with clang's
    #   libclang_rt.ios.a; its Rust builtins are weak and stay;
    # - libavformat's srtp.o: libjami carries its own copy of FFmpeg's srtp.c;
    # - libswscale's framepool.o: the same file as libavfilter's.
    local rt
    mapfile -t rt < <(llvm-ar t "$lib/libyrs.a" | grep -E '^[0-9a-f]{16}-')
    [ ${#rt[@]} -eq 0 ] || llvm-ar d "$lib/libyrs.a" "${rt[@]}"
    llvm-ar d "$lib/libavformat.a" srtp.o
    llvm-ar d "$lib/libswscale.a" framepool.o
    echo "$OUT/jami"
}

case "$STEP" in
    tools) tools ;;
    fetch) tools; fetch ;;
    contrib) tools; fetch; contrib ;;
    daemon) tools; daemon ;;
    libs) libs ;;
    all) tools; fetch; contrib; daemon; libs ;;
    *) echo "unknown step: $STEP" >&2; exit 2 ;;
esac
