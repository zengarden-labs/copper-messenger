#!/usr/bin/env bash
# Make Copper.app from a release build and put it in /Applications (or ~/Applications
# when /Applications is not writable). The `copper` command (~/.local/bin/copper) becomes
# a link to the app's own program, so the terminal and the Dock start the same Copper.
#
#   macos/bundle.sh              build (release) and install the app
#   macos/bundle.sh --no-build   use the last release build
#
# Needs COPPER_JAMI_STATIC (see macos/build.sh) to build. The app is signed for this Mac
# only (ad hoc): enough to run here and for macOS to remember the microphone and camera
# permissions; giving it to others needs a Developer ID and notarisation.
set -euo pipefail

repo="$(cd "$(dirname "$0")/.." && pwd)"
[[ $(uname -s) == Darwin ]] || { echo "macOS only" >&2; exit 1; }

build=1
[[ ${1:-} == --no-build ]] && build=0
target="$(cd "$repo" && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
if ((build)); then
  : "${COPPER_JAMI_STATIC:?set it to the libjami prefix, e.g. ~/builds/copper-macos/jami}"
  (cd "$repo" && cargo build --release -p copper)
fi
bin="$target/release/copper"
[[ -x $bin ]] || { echo "no release build at $bin" >&2; exit 1; }
version="$("$bin" --version | awk '{print $2}')"

dest=/Applications
[[ -w $dest ]] || { dest="$HOME/Applications"; mkdir -p "$dest"; }
app="$dest/Copper.app"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The icon: every size iconutil wants, from the 512 px logo.
set_dir="$work/copper.iconset"
mkdir -p "$set_dir"
src="$repo/assets/icon/copper-512.png"
for s in 16 32 128 256 512; do
  sips -z $s $s "$src" --out "$set_dir/icon_${s}x${s}.png" >/dev/null
  d=$((s * 2))
  sips -z $d $d "$src" --out "$set_dir/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$set_dir" -o "$work/copper.icns"

stage="$work/Copper.app/Contents"
mkdir -p "$stage/MacOS" "$stage/Resources"
cp "$bin" "$stage/MacOS/copper"
cp "$work/copper.icns" "$stage/Resources/copper.icns"
cat >"$stage/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key><string>Copper</string>
	<key>CFBundleDisplayName</key><string>Copper</string>
	<key>CFBundleIdentifier</key><string>io.github.zengardenlabs.copper</string>
	<key>CFBundleExecutable</key><string>copper</string>
	<key>CFBundleIconFile</key><string>copper</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
	<key>CFBundleVersion</key><string>${version}</string>
	<key>LSMinimumSystemVersion</key><string>13.0</string>
	<key>LSApplicationCategoryType</key><string>public.app-category.social-networking</string>
	<key>NSHighResolutionCapable</key><true/>
	<key>NSMicrophoneUsageDescription</key><string>Copper uses the microphone for calls and voice messages.</string>
	<key>NSCameraUsageDescription</key><string>Copper uses the camera for video calls.</string>
</dict>
</plist>
EOF
codesign --force --sign - --identifier io.github.zengardenlabs.copper "$work/Copper.app"

# Replace the old app only now that the new one is complete.
rm -rf "$app"
mv "$work/Copper.app" "$app"
mkdir -p "$HOME/.local/bin"
ln -sfn "$app/Contents/MacOS/copper" "$HOME/.local/bin/copper"
# Spotlight and Launchpad pick it up from here.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$app" 2>/dev/null || true
echo "installed Copper $version in $app (copper → $HOME/.local/bin/copper)"
