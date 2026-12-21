#!/usr/bin/env bash
# Build libjami for copper on macOS (arm64 or x86_64, the machine's own) on a Mac, into
# $COPPER_MACOS_BUILD (default ~/builds/copper-macos), never inside the repository. The
# same daemon and patches as the phones (android/jami.env, mobile/libjami-patches), built
# with the daemon's own macOS recipe (Xcode's command-line tools). Steps:
#   1. tools:   Xcode's SDK, Homebrew's build tools, the Rust toolchain;
#   2. fetch:   the daemon pinned in android/jami.env into $OUT/src, patched;
#   3. contrib: Jami's contribs (FFmpeg, GnuTLS, PJSIP, OpenDHT, dhtnet, …);
#   4. daemon:  libjami (CMake, static, no D-Bus, no plugins);
#   5. libs:    $OUT/jami/{lib,include}, what crates/copper-jami/build.rs links
#               (COPPER_JAMI_STATIC=$OUT/jami).
# Usage: macos/build.sh [tools|fetch|contrib|daemon|libs] (default: all of them).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(dirname "$HERE")"
# shellcheck source=../android/jami.env
source "$REPO/android/jami.env"
OUT="${COPPER_MACOS_BUILD:-$HOME/builds/copper-macos}"
case "$OUT" in "$REPO"/*) echo "refusing to build inside the repository: $OUT" >&2; exit 1 ;; esac
ARCH="$(uname -m)"
[ "$ARCH" = arm64 ] && CARCH=aarch64 || CARCH="$ARCH"
HOST="$CARCH-apple-darwin"
DAEMON="$OUT/src/jami-daemon"
NATIVE="$DAEMON/contrib/native-$CARCH"
PREFIX="$DAEMON/contrib/$HOST"
JOBS="${JOBS:-$(sysctl -n hw.ncpu)}"
STEP="${1:-all}"
# The oldest macOS the app runs on (the contribs' own default is 14.4).
export MACOSX_DEPLOYMENT_TARGET="${COPPER_MACOS_MIN:-14.4}"
export PATH="/opt/homebrew/opt/libtool/libexec/gnubin:$HOME/.cargo/bin:$PATH"
# Homebrew's own libraries must stay out of the build: only the contribs are used.
export PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"

tools() {
    local missing=()
    for t in xcrun cmake ninja autoconf automake libtoolize autopoint pkg-config nasm yasm python3 rustup; do
        command -v "$t" >/dev/null || missing+=("$t")
    done
    if [ ${#missing[@]} -gt 0 ]; then
        echo "missing: ${missing[*]}" >&2
        echo "Xcode tools: xcode-select --install" >&2
        echo "Homebrew: brew install cmake ninja autoconf automake libtool gettext pkg-config nasm yasm" >&2
        echo "Rust: https://rustup.rs" >&2
        exit 1
    fi
    xcrun --show-sdk-path >/dev/null
}

fetch() {
    if [ ! -d "$DAEMON/.git" ]; then
        mkdir -p "$(dirname "$DAEMON")"
        git clone --depth 1 --revision="$JAMI_DAEMON_REV" "$JAMI_DAEMON_URL" "$DAEMON"
    fi
    local have
    have="$(git -C "$DAEMON" rev-parse HEAD)"
    [ "$have" = "$JAMI_DAEMON_REV" ] || { echo "daemon at $have, jami.env pins $JAMI_DAEMON_REV: remove $DAEMON" >&2; exit 1; }
    # Patches go on a clean tree each time, so changing one takes effect: macOS's own
    # (macos/patches), then libjami's shared by every platform (mobile/libjami-patches).
    git -C "$DAEMON" checkout -q -- .
    for p in "$HERE"/patches/*.patch "$REPO"/mobile/libjami-patches/*.patch; do
        [ -e "$p" ] || continue
        patch -s -p1 --forward --no-backup-if-mismatch -d "$DAEMON" < "$p"
    done
}

contrib() {
    mkdir -p "$NATIVE"
    cd "$NATIVE"
    SDKROOT="$(xcrun --show-sdk-path)" ../bootstrap --host="$HOST" --disable-libav --disable-plugin \
        --disable-libarchive --enable-ffmpeg --prefix="$PREFIX"
    make fetch
    nice make -j"$JOBS"
}

daemon() {
    cmake -S "$DAEMON" -B "$OUT/build-daemon" -G Ninja \
        -DCMAKE_OSX_ARCHITECTURES="$ARCH" -DCMAKE_OSX_DEPLOYMENT_TARGET="$MACOSX_DEPLOYMENT_TARGET" \
        -DCMAKE_INSTALL_PREFIX="$OUT/install" \
        -DCMAKE_FIND_ROOT_PATH="$PREFIX" -DCMAKE_PREFIX_PATH="$PREFIX" \
        -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DJAMI_DBUS=OFF -DJAMI_PLUGIN=OFF \
        -DBUILD_CONTRIB=OFF -DCMAKE_BUILD_TYPE="${COPPER_MACOS_BUILD_TYPE:-Release}"
    nice cmake --build "$OUT/build-daemon" --parallel "$JOBS"
    cmake --install "$OUT/build-daemon"
}

libs() {
    local lib="$OUT/jami/lib"
    rm -rf "$OUT/jami"
    mkdir -p "$lib" "$OUT/jami/include"
    for f in "$OUT/install/lib/libjami-core.a" "$PREFIX"/lib/*.a; do
        strip -S -o "$lib/$(basename "$f")" "$f"
    done
    cp -r "$OUT/install/include/jami" "$OUT/jami/include/"
    # The headers the shim (crates/copper-jami/shim) needs besides libjami's.
    cp -r "$PREFIX/include/json" "$PREFIX/include/libavutil" "$OUT/jami/include/"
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
