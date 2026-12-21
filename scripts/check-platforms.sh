#!/usr/bin/env bash
# Type-check the desktop crates for every desktop system from this machine (D-37), so a
# change made on one system does not break another's build:
#   Linux (x86_64-unknown-linux-gnu), macOS (aarch64-apple-darwin), Windows
#   (x86_64-pc-windows-gnu, copper-platform only until the app builds there).
# `cargo check` only: nothing is linked, so no libjami, SDK or Wayland is needed. C code
# of dependencies (openh264) is compiled with `zig cc`, and pkg-config answers from stub
# files, both under $COPPER_CROSS (default ~/builds/copper-cross), never in the repository.
# Needs: rustup, zig (`brew install zig` / `pacman -S zig`).
# Usage: scripts/check-platforms.sh [linux|macos|windows]... (default: all but the host's own
# system, which `cargo check --workspace` covers).
set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT="${COPPER_CROSS:-$HOME/builds/copper-cross}"
case "$OUT" in "$REPO"/*) echo "refusing to write inside the repository: $OUT" >&2; exit 1 ;; esac
export PATH="$HOME/.cargo/bin:$PATH"

host="$(uname -s)"
if [ $# -eq 0 ]; then
    case "$host" in
        Linux) set -- macos windows ;;
        Darwin) set -- linux windows ;;
        *) set -- linux macos windows ;;
    esac
fi

# zig as the C/C++ compiler for one target; cc-rs's own --target is dropped.
wrappers() {
    local triple="$1" zt="$2" dir="$OUT/zig-$1"
    mkdir -p "$dir"
    for t in cc c++; do
        printf '#!/bin/sh\nfor a; do shift; case "$a" in --target=*) ;; *) set -- "$@" "$a" ;; esac; done\nexec zig %s -target %s "$@"\n' "$t" "$zt" > "$dir/$t"
    done
    printf '#!/bin/sh\nexec zig ar "$@"\n' > "$dir/ar"
    chmod +x "$dir"/*
    local v="${triple//-/_}"
    export "CC_$v=$dir/cc" "CXX_$v=$dir/c++" "AR_$v=$dir/ar"
}

# pkg-config files that only say "present": checks never link.
stubs() {
    local dir="$OUT/pkgconfig"
    mkdir -p "$dir"
    for n in wayland-client wayland-server wayland-cursor wayland-egl gbm libdrm libva libva-drm vulkan \
        xkbcommon xkbcommon-x11 dbus-1 x11 x11-xcb xcb alsa libpipewire-0.3 fontconfig freetype2 \
        libudev libinput egl openssl; do
        printf 'Name: %s\nDescription: stub for cross checks\nVersion: 99.0\nLibs:\nCflags:\n' "$n" > "$dir/$n.pc"
    done
    export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_PATH="$dir" PKG_CONFIG_LIBDIR="$dir"
}

check() {
    local triple="$1"; shift
    rustup target list --installed | grep -qx "$triple" || rustup target add "$triple"
    echo "== $triple: $*"
    (cd "$REPO" && cargo check --target "$triple" "$@" 2>&1) \
        | grep -E '^(error|warning)|^ *--> ' | grep -v 'openh264-sys2@' || true
    (cd "$REPO" && cargo check --target "$triple" "$@" --quiet 2>/dev/null) || { echo "FAILED: $triple" >&2; return 1; }
}

command -v zig >/dev/null || { echo "zig is needed (brew install zig / pacman -S zig)" >&2; exit 1; }
stubs
status=0
for sys in "$@"; do
    case "$sys" in
        linux)
            wrappers x86_64-unknown-linux-gnu x86_64-linux-gnu.2.28
            check x86_64-unknown-linux-gnu --workspace --exclude copper-mobile --all-targets || status=1 ;;
        macos)
            wrappers aarch64-apple-darwin aarch64-macos
            check aarch64-apple-darwin --workspace --exclude copper-mobile --exclude hypr-capture --all-targets || status=1 ;;
        windows)
            wrappers x86_64-pc-windows-gnu x86_64-windows-gnu
            check x86_64-pc-windows-gnu -p copper-platform --all-targets || status=1 ;;
        *) echo "unknown system: $sys (linux, macos, windows)" >&2; exit 2 ;;
    esac
done
exit $status
