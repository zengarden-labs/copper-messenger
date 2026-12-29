#!/usr/bin/env bash
# Build the Flutter app (D-29) outside the repository, into $COPPER_MOBILE_BUILD (default
# ~/builds/copper-mobile). Steps:
#   bridge  regenerate the Dart and Rust glue of crates/copper-mobile/src/api (committed);
#   rust    libcopper_mobile.so: crates/copper-mobile with libjami linked in statically
#           ($COPPER_JAMI_STATIC, default ~/builds/copper-android/jami: android/build.sh libs);
#   apk     rust, then the app built: $OUT/copper-flutter.apk;
#   test    the Dart tests (mobile/test);
#   ios-rust  libcopper_mobile.a for arm64 iPhones (aarch64-apple-ios, release), compiled
#           with ios/build.sh's toolchain ($COPPER_IOS_BUILD, default ~/builds/copper-ios),
#           into $OUT/ios/lib; libjami's archives stay apart (the app links them);
#   ios-app   the iPhone app with omarchy-apple-dev's Flutter route ($COPPER_APPLE_DEV,
#           default ~/.local/share/omarchy-apple-dev): $OUT/src/mobile/build/ios-linux/
#           Runner.ipa; COPPER_IOS_INSTALL=1 installs it with xtool. Needs ios-rust's
#           archive in $OUT/ios/lib and the Linux gen_snapshot its setup.sh builds.
# Flutter and the codegen write next to the app (.dart_tool, build/), so they run in a copy
# of the repository, $OUT/src; the generated glue comes back into the tree.
# Flutter is the pinned version ($COPPER_FLUTTER, default ~/builds/flutter-tools/flutter-<v>,
# cloned on first use). Usage: mobile/tools/build.sh [bridge|rust|apk] (default apk).
# COPPER_MOBILE_MODE=debug|release (default debug). COPPER_MOBILE_DEV=1: "Copper Dev", with
# an app id of its own, installed next to the Copper in use.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
REPO="$(dirname "$HERE")"
FLUTTER_VERSION=3.47.6
FRB_VERSION=2.13.0
OUT="${COPPER_MOBILE_BUILD:-$HOME/builds/copper-mobile}"
FLUTTER="${COPPER_FLUTTER:-$HOME/builds/flutter-tools/flutter-$FLUTTER_VERSION}"
export COPPER_JAMI_STATIC="${COPPER_JAMI_STATIC:-$HOME/builds/copper-android/jami}"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
MODE="${COPPER_MOBILE_MODE:-debug}"
STEP="${1:-apk}"

case "$OUT" in "$REPO"/*) echo "refusing to build inside the repository: $OUT" >&2; exit 1 ;; esac

if [ ! -x "$FLUTTER/bin/flutter" ]; then
    mkdir -p "$(dirname "$FLUTTER")"
    git clone -q --depth 1 -b "$FLUTTER_VERSION" https://github.com/flutter/flutter.git "$FLUTTER"
fi
export PATH="$FLUTTER/bin:$HOME/.cargo/bin:$PATH"

# A copy of the working tree (committed or not) to build in.
sync_src() {
    mkdir -p "$OUT/src"
    rsync -a --delete --exclude /target/ --exclude /upstream/ --exclude /.cargo/config.toml \
        --exclude /.claude/ --exclude /ios/app/.build/ --exclude /ios/app/xtool/ \
        --exclude /mobile/build/ --exclude /mobile/.dart_tool/ --exclude /mobile/android/.gradle/ \
        --exclude /mobile/android/local.properties --exclude /mobile/pubspec.lock \
        --exclude __pycache__/ "$REPO/" "$OUT/src/"
}

bridge() {
    command -v flutter_rust_bridge_codegen >/dev/null \
        || cargo install --locked "flutter_rust_bridge_codegen@$FRB_VERSION"
    sync_src
    (cd "$OUT/src/mobile" && CARGO_TARGET_DIR="$OUT/target-host" flutter_rust_bridge_codegen generate)
    mkdir -p "$HERE/lib/src/rust"
    rsync -a --delete "$OUT/src/mobile/lib/src/rust/" "$HERE/lib/src/rust/"
    cp "$OUT/src/crates/copper-mobile/src/frb_generated.rs" "$REPO/crates/copper-mobile/src/"
}

rust() {
    command -v cargo-ndk >/dev/null || cargo install --locked cargo-ndk
    sync_src
    local profile=()
    [ "$MODE" = release ] && profile=(--release)
    (cd "$OUT/src" && CARGO_TARGET_DIR="$OUT/target" nice cargo ndk -t arm64-v8a -P 26 \
        -o "$OUT/jniLibs" build -p copper-mobile "${profile[@]}")
}

apk() {
    rust
    cd "$OUT/src/mobile"
    nice flutter build apk "--$MODE" --target-platform android-arm64 -P "copperJniLibs=$OUT/jniLibs" \
        ${COPPER_MOBILE_DEV:+-P copperDev=1}
    cp "build/app/outputs/flutter-apk/app-$MODE.apk" "$OUT/copper-flutter.apk"
    echo "$OUT/copper-flutter.apk"
}

ios_rust() {
    local ios="${COPPER_IOS_BUILD:-$HOME/builds/copper-ios}"
    sync_src
    # A static archive only (the crate's cdylib would need Apple's linker): cargo rustc.
    # cc-rs asks xcrun for the SDK: ios/build.sh's stand-in.
    # No LTO here: it rewrites the archive's copy of std, which libyrs.a's code uses too.
    (cd "$OUT/src" && PATH="$ios/bin:$PATH" CARGO_PROFILE_RELEASE_LTO=false \
        SDKROOT="$ios/xcode/Developer/Platforms/iPhoneOS.platform/Developer/SDKs/iPhoneOS.sdk" \
        CARGO_TARGET_DIR="$OUT/target" COPPER_JAMI_STATIC="$ios/jami" \
        COPPER_IOS_ROOT="$ios" MIN_IOS_VERSION=15.0 IPHONEOS_DEPLOYMENT_TARGET=15.0 \
        CC_aarch64_apple_ios="$ios/bin/ios-clang" CXX_aarch64_apple_ios="$ios/bin/ios-clang++" \
        AR_aarch64_apple_ios=llvm-ar \
        nice cargo rustc -p copper-mobile --release --target aarch64-apple-ios --crate-type staticlib)
    mkdir -p "$OUT/ios/lib"
    cp "$OUT/target/aarch64-apple-ios/release/libcopper_mobile.a" "$OUT/ios/lib/"
    # Rust's C copies of compiler-rt clash with clang's libclang_rt.ios.a under the app's
    # -all_load (ios/build.sh drops them from libyrs.a for the same reason).
    local a="$OUT/ios/lib/libcopper_mobile.a" y="$OUT/ios/lib/libyrs.a" rt dup shim
    # (cc-rs names the shim's objects the same way: they stay.)
    mapfile -t rt < <(llvm-ar t "$a" | grep -E '^[0-9a-f]{16}-' | grep -vE -- '-(jami_shim|mobile|audio|ios_video)\.o$')
    [ ${#rt[@]} -eq 0 ] || llvm-ar d "$a" "${rt[@]}"
    # libjami's libyrs.a (yffi) is a Rust static library too, with its own std: two
    # copies clash in one app. A copy next to ours (found first: the app's -L for this
    # folder comes before libjami's) leaves out every object libcopper_mobile.a holds
    # already (the same crate from the same compiler) and its allocator shim, so yrs
    # uses the app's one std.
    cp "$ios/jami/lib/libyrs.a" "$y"
    mapfile -t dup < <(llvm-ar t "$y" | grep -Fxf <(llvm-ar t "$a"))
    [ ${#dup[@]} -eq 0 ] || llvm-ar d "$y" "${dup[@]}"
    shim="$(llvm-nm --defined-only -A "$y" 2>/dev/null | sed -nE 's/^[^:]*:([^:]+): .* T .*___rust_alloc$/\1/p' | head -1)"
    [ -z "$shim" ] || llvm-ar d "$y" "$shim"
    echo "libyrs.a: ${#dup[@]} objects shared with libcopper_mobile.a and the allocator shim ($shim) left out" >&2
    echo "$OUT/ios/lib/libcopper_mobile.a"
}

ios_app() {
    local oad="${COPPER_APPLE_DEV:-$HOME/.local/share/omarchy-apple-dev}"
    local snap="$FLUTTER/bin/cache/artifacts/engine/ios-release/gen_snapshot_arm64"
    file -b "$snap" 2>/dev/null | grep -q ELF || {
        echo "$snap is not the Linux build: FLUTTER=$FLUTTER/bin/flutter $oad/flutter/setup.sh" >&2
        exit 1
    }
    [ -f "$OUT/ios/lib/libcopper_mobile.a" ] || { echo "no $OUT/ios/lib/libcopper_mobile.a: run ios-rust" >&2; exit 1; }
    sync_src
    (cd "$OUT/src/mobile" && flutter pub get >/dev/null)
    local install=()
    [ "${COPPER_IOS_INSTALL:-0}" = 1 ] && install=(--install)
    COPPER_MOBILE_IOS_LIB="$OUT/ios/lib" FLUTTER="$FLUTTER/bin/flutter" \
        bash "$oad/flutter/build.sh" "${install[@]}" "$OUT/src/mobile"
}

dart_test() {
    sync_src
    (cd "$OUT/src/mobile" && flutter test)
}

case "$STEP" in
    bridge) bridge ;;
    test) dart_test ;;
    ios-app) ios_app ;;
    ios-rust) ios_rust ;;
    rust) rust ;;
    apk) apk ;;
    *) echo "unknown step: $STEP (bridge, test, rust, apk, ios-rust, ios-app)" >&2; exit 2 ;;
esac
