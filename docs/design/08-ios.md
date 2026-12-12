# copper for iOS

**Paused since 2026-12-12 (D-34):** the phone app is the Flutter app (`12-flutter.md`);
the SwiftUI app below gets no new work. Its libjami build and native code feed the Flutter
app's iOS side.

Copper's own SwiftUI app on libjami (D-32), built and installed from Linux: no Mac, no
Xcode. Same id as Android (`io.github.zengardenlabs.copper`), same daemon revision, the look
Android and the desktop share.

## Architecture

```
ios/build.sh        libjami for arm64 iPhoneOS: tools, fetch, contrib, daemon, libs
ios/tools/xcrun     Xcode's xcrun on Linux: clang, LLVM's tools, xtool's SDK and linker
ios/patches/        small diffs to Jami's daemon tree (contrib recipes)
ios/app/            the app: a Swift package for xtool (xtool.yml, Package.swift)
  Sources/JamiBridge  C interface to libjami (C++) for Swift
  Sources/Copper        the SwiftUI screens
```

**libjami** is built by Jami's own iOS recipe (`contrib/bootstrap
--host=aarch64-apple-darwin_ios`, then CMake with `CMAKE_SYSTEM_NAME=iOS`), as
jami-client-ios's `compile-ios.sh` does it on a Mac. On Linux:

- the compilers are Ubuntu's (or Arch's) clang with `-target arm64-apple-ios15.0` and
  xtool's iPhoneOS SDK; the linker is xtool's `ld64.lld` (statically linked; the
  distribution's LLVM 21 linker cannot read the SDK's `.tbd` files, `arm64e.x1`);
- `xcrun`, `xcode-select`, `sw_vers`, `lipo` and Apple's `libtool` are small stand-ins in
  `$OUT/bin`, so the recipes run unchanged;
- fixes: argon2 installs into `lib/` (patch 0001); C++ module scanning off in the
  contribs' CMake toolchain (`clang-scan-deps` cannot run `xcrun clang++`); yffi (Rust)
  links through the iOS clang (`rustup target add aarch64-apple-ios`).

`ios/build.sh libs` leaves `$OUT/jami/{lib,include}`: debug info stripped, and three
duplicate objects dropped, because SwiftPM links the app with `-all_load` and LLVM's
linker refuses a symbol defined twice (Apple's does not): Rust's C copies of compiler-rt
in `libyrs.a`, libavformat's `srtp.o` (libjami has its own), libswscale's
`framepool.o` (libavfilter's).

**The bridge** compiles the desktop's own shim (`crates/copper-jami/shim/jami_shim.cpp`,
linked into `Sources/JamiBridge`): the same JSON calls and signals as the desktop, so a
method added there serves both. The phones' libjami is newer than Arch's (20260917): it
calls exposed services "shared" (`COPPER_JAMI_SHARED_SERVICES` maps the names) and passes
`long` where Linux's `int64_t` is `long` but Apple's is `long long` (the shim converts
each C type). `jami_bridge.cpp` adds what only a phone needs: on iOS libjami asks the app
for its folders (`GetAppDataPath`: files, config, cache) and the device's name
(`GetDeviceName`); unanswered, its paths are empty and nothing is kept. Copper answers
before `init` with Application Support/jami (and `config` in it), Caches/jami and the
iPhone's name. It also adds Argon2id for the backup's key.

**Screens** (`Sources/Copper`): `Model` holds the account, conversations, messages and
names, fed by the signals (the desktop's `model.rs` rules: message kinds, titles, names);
`RestoreView` is Android's restore (device flow, `index.json`, Argon2id + CryptoKit's
ChaCha20-Poly1305 in `Backup`, then `addAccount` with `Account.archivePath`);
`MainView` the bar along the bottom over `ChatsView` (and `ConversationView`),
`ContactsView` (presence through `subscribeBuddy`) and `SettingsView` (account, devices,
theme). Themes: `ios/tools/themes.py` turns `android/themes/*.toml` (Android's copies of
Omarchy's) into `Themes.swift`; `Theme` reads the chosen palette, the root view is drawn
again when it changes, and "same as my Omarchy desktop" takes the theme the desktop sends
its devices (`IncomingAccountMessage` from our own URI, `application/x-copper-theme+json`).
Files as the desktop handles them: a `data-transfer` message carries the file's id, name
and size; `downloadFile` saves it into Documents/Copper, and libjami links each file of a
conversation from `<account>/conversation_data/<conversation>/<file id>` (a symbolic link
to a download, the file for one sent), which is how `savedFile` finds it; `DataTransferEvent`
6 finished, 7 to 11 failed. A picked file is copied into Documents/Copper/sent before
`sendFile`. Photos are sent upright: a JPEG with an EXIF turn, and every HEIC, is drawn
again with its pixels the right way up and sent as JPEG (the desktop ignores EXIF
orientation). Voice messages (`Voice.swift`): iOS plays .m4a, .mp3, .wav, .aac and
.flac itself; the desktop's .ogg (Opus) goes through libjami's own FFmpeg
(`copper_audio_to_wav` in the bridge: its ogg demuxer, libopus, swresample) into a 16-bit
.wav in Caches/copper-voice, once; `AVAudioFile` gives its length and level bars. The
desktop's transcript (a reply starting with `📝 `) shows under the voice message. Recording
(`Recorder`): `AVAudioRecorder`, AAC mono 44.1 kHz in `audio_YYYYMMDD_HHMMSS.m4a`, the
name and format Jami for Android uses; under half a second is dropped. Calls (`Calls.swift`):
libjami's own iOS audio layer (`coreaudio/ios/corelayer.mm`, VoiceProcessingIO) plays
and records them and sets up the audio session, so `LIBJAMI_FLAG_NO_LOCAL_AUDIO` is off
(video stays off); `placeCallWithMedia`/`acceptWithMedia` with one audio MediaMap,
`muteLocalMedia`, `IncomingCall` and `StateChange`; the speaker is the app's
`overrideOutputAudioPort`. The layer's default output (0, `built_in_spk`) forces the
loudspeaker, so copper sets output 3 (`receiver`, no override: a Bluetooth headset if one
is on, else the earpiece) at start; the button follows `routeChangeNotification`. `UIBackgroundModes: audio` keeps a call going when locked. Video (`Camera.swift`,
`JamiBridge/video.cpp`): on iOS libjami leaves the camera to the app (VideoInputMode
ManagedByClient), so copper adds one device, `camera` (BGRA, 720x1280, 30 fps,
`addVideoDevice`), libjami asks for it with `StartCapture`/`StopCapture`, and each
AVCapture picture (portrait, not mirrored) goes in through `getNewFrame`/`publishFrame`;
front or back is the app's choice, libjami sees one camera. The other side's video: the
shim's sinks (`attachSink` on `DecodingStarted` whose id holds the call's,
`copper_jami_sink_frame` on every screen refresh into a CGImage). An audio call gets
video with `requestMediaChange`; the other side's request is answered with its video
taken and our camera off (`answerMediaChangeRequest`).
`Info.plist` (merged by xtool) opens Documents to the Files app. Names as on the desktop:
the profiles the daemon keeps (`<account>/profiles/<base64 uri>.vcf`), `ProfileReceived`,
then the name server (`lookupAddress`), asked again once the account is online. Debug builds check the
decoder once against `crates/copper-backup/testdata/sample.copperbk` (a line on the restore
screen).

**The app** is a Swift package: `xtool dev` in `ios/app` builds it (seconds), signs it with
the Apple ID of `xtool auth` and installs it on the iPhone over USB. `Package.swift` finds
libjami in `~/builds/copper-ios/jami` (or `COPPER_IOS_JAMI`) and links every library there.
Copper's own parts shared with Android go into Rust crates through UniFFI (one-copper
question 4), when the first one is needed.

## Building

Needs xtool (`xtool setup`: Apple ID, the Darwin SDK; on Omarchy `omarchy-apple-dev`),
and for libjami: clang, lld, llvm, cmake, ninja, autotools, pkg-config, nasm/yasm and Rust
(`ios/build.sh tools` names what is missing). `ios/build.sh` builds libjami on this
machine (first build about 20 minutes on 28 threads); `scripts/remote-build.sh ios` runs
it on another Linux machine (`COPPER_BUILD_HOST`), sends that machine the SDK and linker
once, and copies `jami/` back. Then `cd ios/app && xtool dev`.

An iPhone plugged into a Linux machine also offers USB tethering: NetworkManager takes it
as a wired connection and routes the internet through the phone. To keep it out:
`unmanaged-devices=driver:ipheth` in a `[keyfile]` section of a file in
`/etc/NetworkManager/conf.d/`.

## Limits

- No simulator: everything runs on a real iPhone.
- A free Apple account: the app opens for 7 days after `xtool dev`; no Apple push, so
  messages arrive only while Copper is open (push with a paid account, PLAN P5). On the
  phone the app's id carries the team (`XTL-<team>.io.github.zengardenlabs.copper`).
- libjami's log goes to the system log (`LIBJAMI_FLAG_SYSLOG`): `idevicesyslog -p Copper`
  reads it over USB.
- Right after a restore the account lists its conversations, but each one is cloned
  from one of your other devices; until then libjami drops a message sent to it. The
  chat says it is still arriving and offers no input.

## Verified (2026-12-03)

A test app with the bridge showed libjami's version and "daemon started" on an iPhone
(iOS 27). Not tried yet: an account, the network, a message, a call.
