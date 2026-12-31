# One desktop app for Linux, macOS and Windows

D-37 (decided 2026-12-21, dzanaga with Diego): one repository, one desktop app. GPUI runs on
all three systems, so Linux, macOS and Windows are the same app (`crates/copper`) with a thin
layer per system. A feature built on one desktop reaches the others; what a system lacks
answers "not available here" instead of breaking its build.

## Layers

```
crates/
  copper-jami, copper-backup, copper-sync, copper-quick, copper-theme   the same everywhere
  copper-platform/    what Copper asks of the system: one API, one folder per system
    src/lib.rs, dirs.rs, window.rs, tray.rs, idle.rs, secrets.rs, process.rs   the API
    src/linux/        Omarchy and Hyprland
    src/macos/        macOS
    src/unsupported/  Windows (and any other system) until it gets its own folder
  copper-desk/        desktop share: portable side (source, signal, view, ink) and each
                      system's capture (Linux: share, preview, portal, va, ink_wayland;
                      elsewhere unsupported/, the same API)
  copper/             the app; calls copper-platform, never the system
    setup/            installing on the desktop: mod.rs (shared), omarchy.rs, macos.rs,
                      unsupported.rs, the same functions in each
android/ ios/ macos/  each platform's libjami build (all on android/jami.env and
                      mobile/libjami-patches) and packaging; windows/ later
```

**The rule**: `crates/copper` does not run `xdg-open`, `notify-send`, `hyprctl`, read `/proc`
or `XDG_*`, or link Wayland or D-Bus. It asks `copper_platform` (`open`, `trash`, `notify`,
`dirs`, `window`, `tray`, `idle`, `secrets`, `process`, `has_desktop`). A function added to
`copper-platform`'s API must be added to each system's folder, or that system stops building:
nothing falls behind unnoticed. Per-system app modules (`setup/`) follow the same pattern:
the same public functions in each file, picked with `cfg` in `mod.rs`.

External tools Copper uses on every system (`ffmpeg`, `mpv`, `yt-dlp`, `curl`, `gh`,
`superwhisper`, `syncthing`) stay plain commands: they exist on macOS through Homebrew.

## What each system does

| | Linux (Omarchy) | macOS | Windows |
|---|---|---|---|
| Folders | XDG (`~/.local/share`, `~/.config`, `~/.cache`, `$XDG_RUNTIME_DIR`) | `~/Library/Application Support`, `~/Library/Caches`, `$TMPDIR` | `%APPDATA%`, `%LOCALAPPDATA%` (stub) |
| Jami's data | `$XDG_DATA_HOME/jami` | `~/Library/Application Support/jami` (libjami reads only `$HOME`) | – |
| Open, trash | `xdg-open`, `gio trash` | `open`, NSFileManager (Put Back works) | not yet |
| Notifications | `notify-send` with the person's picture | `osascript` (no picture; a bundled app will use UserNotifications) | not yet |
| Keyring | Secret Service (`secret-tool`, stdin) | login Keychain | not yet |
| Idle | `ext-idle-notify-v1` | Core Graphics, checked every 10 s | not yet |
| Window hidden | `special:copper` workspace, two shapes | the app hides (⌘H), one shape | not yet |
| Tray | StatusNotifierItem (`ksni`) | menu bar (`tray-icon`, which Windows will use) | not yet |
| Start at login | systemd user unit | LaunchAgent `io.github.zengardenlabs.copper` | not yet |
| Shortcut, bar pin | Hyprland binding, Omarchy shell | none (not offered) | none |
| Desktop share | gliff (capture, Vulkan/VA-API or CPU) | watch only (CPU decode); sharing not yet | – |
| Jami's screen share | desktop portal | not yet (libjami can capture the screen itself) | – |
| libjami | Arch's `jami-daemon` (D-36 proposes Copper's own) | Copper's own, static (`macos/build.sh`) | – |

The XDG variables win on every system when set: test profiles (`COPPER_PROFILE`) set them.
On macOS libjami ignores them, so a test profile must set `HOME` too (it already does on
Linux for ALSA): then nothing touches the user's real Jami data.

## Building on macOS

```
macos/build.sh                      # libjami: Xcode's command-line tools and Homebrew's
                                    # cmake ninja autoconf automake libtool nasm yasm
export COPPER_JAMI_STATIC=~/builds/copper-macos/jami
cargo build -p copper               # into the target dir of .cargo/config.toml
macos/bundle.sh                     # release build → /Applications/Copper.app
```

- `macos/bundle.sh` makes the app: the icon from `assets/icon/copper-512.png`, an Info.plist
  with the microphone and camera descriptions (macOS asks for them only with these), an ad
  hoc signature (enough on this Mac; others need a Developer ID and notarisation), and
  `~/.local/bin/copper` as a link to the app's program. macOS's bash is 3.2: no `'` inside
  `${…}` in its scripts.

- GPUI compiles its Metal shaders at start (`runtime_shaders`, macOS only), so no full Xcode
  is needed. A release built with Xcode may precompile them.
- `macos/patches/` holds macOS-only changes to Jami's tree (minizip without zstd: CMake 4
  refuses minizip-ng's fetched zstd).
- The linker warns about duplicate Rust symbols in `libyrs.a` (Jami's Rust Yjs library,
  built by the same compiler as Copper); the link succeeds. `ios/build.sh` drops the
  clashing objects for LLVM's linker; macOS may do the same if the warnings turn into
  errors.

## Keeping every build working

`scripts/check-platforms.sh` type-checks the desktop crates for the other systems from any
machine (`cargo check` with `zig cc` for C code and stub pkg-config files, nothing linked):
from a Mac it checks Linux and Windows, from Linux it checks macOS and Windows. Run it
before pushing a change to shared code.

## Next

- macOS: a Developer ID signature and notarisation for others' Macs, notifications through UserNotifications, sharing the screen
  (ScreenCaptureKit into gliff's CPU or VideoToolbox encoder), the fallback share through
  libjami's own screen capture, a global shortcut.
- Windows: `copper-platform/src/windows/`, the socket (`copper-quick` uses Unix sockets;
  Windows has named pipes), `localtime_r` and `exec` in the app, libjami's Windows build.
- Releases: tags per platform (`desktop-v…`, `android-v…`) from one tree.
