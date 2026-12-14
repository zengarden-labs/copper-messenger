#!/usr/bin/env bash
# Build copper for Android: Jami Android (pinned in jami.env) with Copper's overlay and
# patches, into $COPPER_ANDROID_BUILD (default ~/builds/copper-android), never inside the
# repository. Steps:
#   1. fetch the pinned client and daemon into $OUT/src (once);
#   2. copy the client's gradle project into $OUT/work (the daemon is linked, so its
#      contrib build in daemon/contrib/ is kept between builds);
#   3. lay android/overlay over it, generate the icons, apply android/patches;
#   4. gradle assembleNoPushDebug for $ABIS (default arm64-v8a), copy the APK to
#      $OUT/copper-<version>.apk.
# Usage: android/build.sh [prepare|daemon|libs|apk] (default apk).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(dirname "$HERE")"
# shellcheck source=jami.env
source "$HERE/jami.env"
OUT="${COPPER_ANDROID_BUILD:-$HOME/builds/copper-android}"
SRC="$OUT/src/jami-client-android"
WORK="$OUT/work"
ABIS="${ABIS:-arm64-v8a}"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
STEP="${1:-apk}"
# Cross builds must not see this machine's pkg-config files (gnutls found the host's
# tss2 and failed): an empty default path; the contrib build's PKG_CONFIG_PATH still applies.
export PKG_CONFIG_LIBDIR="$OUT/no-host-pkgconfig"
mkdir -p "$PKG_CONFIG_LIBDIR"

case "$OUT" in "$REPO"/*) echo "refusing to build inside the repository: $OUT" >&2; exit 1 ;; esac

# swig, yasm, nasm, gperf and meson: the system's, else Arch's packages unpacked under
# $OUT/hosttools (no root needed; `android/build.sh hosttools` fetches and checks them).
hosttools() {
    local t="$OUT/hosttools"
    mkdir -p "$t/pkgs" "$t/root"
    for u in $(pacman -Sp swig yasm nasm gperf meson python-tqdm); do
        local f="$t/pkgs/${u##*/}"
        [ -f "$f" ] || { curl -sSfL -o "$f" "$u"; curl -sSfL -o "$f.sig" "$u.sig"; }
        gpg --homedir /etc/pacman.d/gnupg --verify "$f.sig" "$f" 2>/dev/null
        tar -C "$t/root" -xf "$f" --exclude .PKGINFO --exclude .BUILDINFO --exclude .MTREE --exclude .INSTALL
    done
}
need_meson=no
command -v meson >/dev/null || need_meson=yes
if ! command -v swig >/dev/null && [ -x "$OUT/hosttools/root/usr/bin/swig" ]; then
    export PATH="$OUT/hosttools/root/usr/bin:$PATH"
    SWIG_LIB="$(echo "$OUT"/hosttools/root/usr/share/swig/*)"
    export SWIG_LIB
fi
if [ "$need_meson" = yes ] && [ -x "$OUT/hosttools/root/usr/bin/meson" ]; then
    export PATH="$PATH:$OUT/hosttools/root/usr/bin"
    PYTHONPATH="$(echo "$OUT"/hosttools/root/usr/lib/python3*/site-packages)${PYTHONPATH:+:$PYTHONPATH}"
    export PYTHONPATH
fi

fetch() {
    if [ ! -d "$SRC/.git" ]; then
        mkdir -p "$(dirname "$SRC")"
        git clone --depth 1 --revision="$JAMI_ANDROID_REV" "$JAMI_ANDROID_URL" "$SRC"
    fi
    if [ ! -d "$SRC/daemon/.git" ]; then
        rmdir "$SRC/daemon" 2>/dev/null || true
        git clone --depth 1 --revision="$JAMI_DAEMON_REV" "$JAMI_DAEMON_URL" "$SRC/daemon"
    fi
    local have
    have="$(git -C "$SRC" rev-parse HEAD)"
    [ "$have" = "$JAMI_ANDROID_REV" ] || { echo "client at $have, jami.env pins $JAMI_ANDROID_REV: remove $SRC" >&2; exit 1; }
    have="$(git -C "$SRC/daemon" rev-parse HEAD)"
    [ "$have" = "$JAMI_DAEMON_REV" ] || { echo "daemon at $have, jami.env pins $JAMI_DAEMON_REV: remove $SRC/daemon" >&2; exit 1; }
    # libjami's patches for both phones (mobile/libjami-patches), on a clean tree each
    # time so a changed patch takes effect.
    git -C "$SRC/daemon" checkout -q -- .
    for p in "$REPO"/mobile/libjami-patches/*.patch; do
        [ -e "$p" ] || continue
        patch -s -p1 --forward --no-backup-if-mismatch -d "$SRC/daemon" < "$p"
    done
}

prepare() {
    mkdir -p "$WORK/jami-android"
    ln -sfn "$SRC/daemon" "$WORK/daemon"
    # A fresh copy of the upstream sources every time (patched files return to their
    # original first); build outputs and the generated SWIG bindings are kept.
    rsync -a --delete \
        --exclude '/build/' --exclude '/app/build/' --exclude '/libjamiclient/build/' \
        --exclude '/app/.cxx/' --exclude '/.gradle/' --exclude '/.kotlin/' \
        --exclude '/libjamiclient/src/main/java/net/jami/daemon/' \
        --exclude '/app/src/collabeditor/node_modules/' \
        --exclude '/local.properties' --exclude '/copper/' \
        "$SRC/jami-android/" "$WORK/jami-android/"
    rm -rf "$WORK/jami-android/copper"
    rsync -a "$HERE/overlay/" "$WORK/jami-android/"
    # Jami's notification icon is a PNG per density, and a phone takes those over copper's
    # vector (drawable/ic_ring_logo_white.xml): the notifications showed Jami's logo.
    rm -f "$WORK"/jami-android/app/src/main/res/drawable-*dpi/ic_ring_logo_white.png
    python3 -I "$HERE/tools/svg2vd.py" "$REPO/assets/icons" "$WORK/jami-android/copper/res/drawable" >/dev/null
    # The phone is built in Copper's own theme (android/themes/copper.toml, discussion
    # 2026-12-12-phone-shapes); COPPER_ANDROID_THEME=<colors.toml> builds in another
    # (the desktop's: ~/.local/state/omarchy/current/theme/colors.toml), =default the fallback.
    local theme="${COPPER_ANDROID_THEME:-$HERE/themes/copper.toml}"
    python3 -I "$HERE/tools/brand.py" "$REPO/crates/copper-theme/src/lib.rs" "$WORK/jami-android/copper/res" "$theme"
    python3 -I "$HERE/tools/square.py" "$WORK/jami-android/app/src/main/res" "$WORK/jami-android/copper/res"
    local theme_name
    theme_name="$(cat "$(dirname "$(dirname "$theme")")/theme.name" 2>/dev/null || true)"
    python3 -I "$HERE/tools/themes.py" "$WORK/jami-android" "$HERE/themes" "$HERE/tools/brand.py" "$theme" "$theme_name"
    python3 -I "$HERE/tools/restore.py" "$WORK/jami-android" "$REPO/crates/copper/github-app.json"
    python3 -I "$HERE/tools/look.py" "$WORK/jami-android"
    python3 -I "$HERE/tools/wake.py" "$WORK/jami-android"
    python3 -I "$HERE/tools/cards.py" "$WORK/jami-android"
    python3 -I "$HERE/tools/copperlook.py" "$WORK/jami-android"
    for p in "$HERE"/patches/*.patch; do
        [ -e "$p" ] || continue
        patch -s -p1 --forward --no-backup-if-mismatch -d "$WORK/jami-android" < "$p"
    done
    echo "sdk.dir=$ANDROID_HOME" > "$WORK/jami-android/local.properties"
    # The daemon's Java bindings (net.jami.daemon), as Jami's compile.sh makes them.
    (cd "$SRC/daemon/bin/jni" && PACKAGEDIR="$WORK/jami-android/libjamiclient/src/main/java" ./make-swig.sh >/dev/null)
}

gradle() {
    cd "$WORK/jami-android"
    ./gradlew --no-daemon -Parchs="$ABIS" "$@"
}

# libjami as static libraries for the Flutter app (mobile/, D-29), like ios/build.sh's
# libs step: libjami-core.a from the gradle CMake build, the contribs, and the headers
# the shim (crates/copper-jami/shim) needs, into $OUT/jami/{lib,include}. copper-jami links
# them when COPPER_JAMI_STATIC points there.
libs() {
    gradle buildCMakeRelWithDebInfo
    local core contrib="$WORK/daemon/contrib/aarch64-linux-android"
    core="$(ls -t "$WORK"/jami-android/app/.cxx/RelWithDebInfo/*/arm64-v8a/libjami-core.a | head -1)"
    local strip
    strip="$(echo "$ANDROID_HOME"/ndk/*/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-strip | awk '{print $NF}')"
    rm -rf "$OUT/jami"
    mkdir -p "$OUT/jami/lib" "$OUT/jami/include/jami"
    for f in "$core" "$contrib"/lib/*.a; do
        # libjami-core.a holds LTO bitcode, which strip refuses: copied as it is.
        "$strip" -S -o "$OUT/jami/lib/$(basename "$f")" "$f" 2>/dev/null || cp "$f" "$OUT/jami/lib/"
    done
    cp "$WORK"/daemon/src/jami/*.h "$OUT/jami/include/jami/"
    # FFmpeg's headers too: copper-jami's audio.cpp decodes voice messages with them.
    for h in json libavutil libavcodec libavformat libswresample; do
        cp -r "$contrib/include/$h" "$OUT/jami/include/"
    done
    echo "$OUT/jami"
}

[ "$STEP" = hosttools ] && { hosttools; exit 0; }
fetch
prepare
case "$STEP" in
    prepare) ;;
    daemon) gradle buildCMakeDebug ;;
    libs) libs ;;
    apk)
        gradle assembleNoPushDebug
        apk="$(ls -t "$WORK"/jami-android/app/build/outputs/apk/noPush/debug/*.apk | head -1)"
        # Named by its version (versionName from patches/0001), e.g. copper-0.1.0.dev2.apk.
        ver="$(sed -n 's/^+ *versionName = "\(.*\)"$/\1/p' "$HERE/patches/0001-copper-identity.patch")"
        cp "$apk" "$OUT/copper-${ver:-debug}.apk"
        echo "$OUT/copper-${ver:-debug}.apk"
        ;;
    *) echo "unknown step: $STEP" >&2; exit 2 ;;
esac
