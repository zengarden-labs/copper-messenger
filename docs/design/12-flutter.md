# copper for the phones in Flutter (D-29)

One app for Android and iOS: Flutter screens on the Rust crates the desktop uses. It
replaces Android 0.1.x (Jami Android reskinned) and the SwiftUI app once it reaches the
daily bar; until then both stay as they are.

## Architecture

```
crates/copper-mobile/        the Rust side: src/api/copper.rs is what Dart calls
                           (flutter_rust_bridge 2.13.0; frb_generated.rs is generated)
crates/copper-jami/          libjami through the desktop's shim; on a phone it links the
                           static libjami of COPPER_JAMI_STATIC, and shim/mobile.cpp
                           answers libjami's GetAppDataPath and GetDeviceName
mobile/                    the Flutter app (Flutter 3.47.6, pinned in tools/build.sh)
  lib/src/rust/            the Dart side of the bridge (generated, committed)
  lib/model.dart           state fed by libjami's signals
  lib/github.dart          GitHub's device flow and the backup repository (as on iOS)
  lib/screens/             restore, chats, conversation
  plugins/copper_native/     iOS only: its Swift package links libcopper_mobile.a and
                           libjami into the app (as ios/app/Package.swift does)
  tools/build.sh           bridge | rust | apk | ios-rust | ios-app, in a copy under
                           ~/builds/copper-mobile
```

**Sharing a build**: the pre-release `android-latest` on GitHub holds the newest
release APK as `copper-android.apk` (one link for testers; its tag is not a version, so
the desktop updater skips it). After `COPPER_MOBILE_MODE=release mobile/tools/build.sh apk`
(or `scripts/remote-build.sh mobile apk`): copy the APK to a file named
`copper-android.apk`, `gh release upload android-latest copper-android.apk --clobber`,
put the commit in its notes, and move the tag (`git tag -f android-latest && git push -f
origin android-latest`). APKs are signed with the
build machine's debug key: a build from another machine does not install over it.

**libjami on Android** comes from `android/build.sh libs`: the gradle CMake build's
`libjami-core.a` (LTO bitcode: the NDK's lld links it, strip cannot touch it), the
contribs' archives and the headers, in `~/builds/copper-android/jami`. `copper-jami`'s
build script links them statically into `libcopper_mobile.so` (with the NDK's static
libc++), which Flutter loads; no Java is involved. The phones' daemon is newer than
Arch's, so the shim is built with `COPPER_JAMI_SHARED_SERVICES`. libjami starts with its
local audio for calls and no local video (the camera comes later).

**Look** (`lib/theme/`): Copper's own theme and Omarchy's from `android/themes/*.toml`
(the files Android and iOS use; `tools/themes.py` writes `palettes.g.dart`, with green,
blue and the `role_` lines copper.toml sets: buttons' fill, bubbles, rim, wire, ink), the
roles of iOS's `Theme.swift` (panel, bar, raised, hair, mine, …) plus the Copper look's
(theirs, fill, rim, wire, ink, verdigris, cupric), Google Sans (`fonts/` links to
Android's copies; the slanted bold for titles). The theme is Copper's by default (settings
from before it start there once); "Same as my desktop" takes the theme the desktop sends
its devices (`application/x-copper-theme+json` account message). The choice and the shape
are kept in `copper-settings.json` in the app's folder. Icon: the mark on black
(`assets/icon/copper.svg`), adaptive on Android, one 1024 px image on iOS.

**Shapes** (`lib/theme/shape.dart`, `title.dart`, `edge.dart`), ported from the Kotlin
app's `CopperShape.kt`, `CopperTitle.kt` and `CopperEdge.kt` with the same numbers: the
tear is mulberry32 seeded with Java's `String.hashCode` of a contact's Jami id (a group's
conversation id) or a message's id, so both apps tear a thing the same way. `CopperBorder`
is an `OutlinedBorder` (buttons, the new chat button, bubbles): the shape leaves room for
the ink shadow and paints the shadow as the offset copy minus the shape. `ShapedAvatar`
paints the shadow, the rim and the fill and clips its child to the inner shape. The edge is
a `CustomPaint` over every screen (`MaterialApp.builder`) with a rotating `SweepGradient`;
Flutter cannot read the screen's corner radius, so it uses 44 on iOS and 28 on Android.
A chat with unread messages has its rim in verdigris. Not yet: the rim red while someone
calls, the light theme. Your own picture: `accounts()` reads it from the account's `profile.vcf`,
`set_profile` sends the name and a 256 px square PNG through `updateProfile` (2026-12-15);
the square comes from `screens/crop.dart` (an upright copy in an InteractiveViewer, its
transform turned into `[x, y, side]` in pixels), 2026-12-16.

**Unread and ticks**: `conversations()` gives each chat libjami's count
(`countInteractions` from our member entry's `lastDisplayed`, not counting our own, as
Jami's apps count), then Dart adds incoming messages; opening a chat, coming back to it, or
replying from its notification calls `mark_read` (`setMessageDisplayed` on the newest
message). Messages carry libjami's per-member `status` and the `Status` event moves it
forward; `ticksOf` is the desktop's `Model::ticks`.

**Cards** (`lib/card.dart`): a text whose last line is `⟦copper⟧{json}` (or the old
`⟦joma⟧`) is read as the desktop's `feed::Card` (the fields a card shows) and drawn as one;
links open in the browser (url_launcher). Dart tests: `remote-build.sh mobile test`.

**Replies and reactions**: `send` takes `reply_to`; `react` sends the emoji as libjami's
reaction (`sendMessage` flag 2), `unreact` empties our reaction's message, as the desktop
does. Messages carry their `reactions`; `Reacted` and `Unreacted` (libjami's
`ReactionAdded`, `ReactionRemoved`) change them, and a message that is itself a reaction
(`react_to` set) is not shown. `edit` changes our message's text (empty deletes it, a
file's message withdraws the file); messages carry `edited`, and an edit's own commit
(`edit_of` set) is not shown.

**Pictures**: `names()` and the `Profile` event read a peer's vCard `PHOTO` (base64,
folded or not, as the desktop's `avatar::vcard_photo`) and keep it as
`<support>/avatars/<id>-<hash>.png|jpg` (a new picture gets a new name, since images are
cached by path; the peer's older one goes); the avatar draws it clipped to its shape.

**Notifications**: Copper has no push, so it notifies only while libjami runs.
`CopperApplication` starts one Flutter engine for the process and the activity attaches to
it without destroying it, so Dart and libjami go on with no screen; `CopperService`, a
foreground service (`specialUse`) with a quiet "Running" notification, keeps the process
alive, also from boot. Dart decides (`lib/notify.dart`: a message from someone else, not
on screen, at most three days old; requests) and `Notify.kt` posts one notification per
conversation in Android's messaging style with Reply, on the channel `copper/notify`. The
first start asks for the permission, then once to be left out of battery optimisation.
Its accounts reach the DHT through libjami's proxy (`Account.proxyEnabled`, given to
`addAccount` with a restored account, since changing it while libjami loads the archive
left the phone without sync until a restart; set at start for older accounts): as a DHT node, libjami kept the radio awake and the battery
lasted a day in standby (Wi-Fi, ~2.8 %/h). With the proxy, one night on LTE (roaming,
Wi-Fi off; 2026-12-12/13, 10 h): ~1.7 %/h, no Wi-Fi wakeups, but Copper held the cellular
radio active 6 h 25 min (next app ~20 min): ~17,600 packets, 1.7 MB, 1,183 wakeups,
23 s of CPU, likely the proxy connection's keepalives. One night on Wi-Fi (2026-12-13/14,
~10 h, screen off, deep idle): ~0.45 %/h (one percent every 1 h 55 min to 2 h 20 min,
about 5 % over the night), Copper 6 s of CPU; the battery's daily steps, since Android
reset the detailed stats when the phone was plugged in at 93 %. Good enough on Wi-Fi;
on LTE, fewer keepalives or push through UnifiedPush if the 1.7 %/h matters.
On iOS (no push without a paid developer account, user's choice 2026-12-10: "check now
and then") `AppDelegate.swift` posts the same notifications locally, grouped by
conversation, with Reply, while the app runs and in the half minute iOS gives after
leaving it; a background refresh (`copper.refresh`, `UIBackgroundModes: fetch`, 15 minutes
at the earliest, iOS picks the time) wakes the app, `wake()` tells libjami the network
changed (`connectivityChanged`) and it has about 25 s to fetch. Only a suspended app has
its engine: one iOS ended is not woken into Dart.

**Calls (Android, audio)**: libjami plays and records the call itself (AAudio, usage
voice communication), so on Android it starts without `NO_LOCAL_AUDIO` (and, for video,
without `NO_LOCAL_VIDEO`). `lib/calls.dart` holds the one call (a second caller is refused,
busy; the same person calling again ends ours and rings, `jamiId` compares them: on
2026-12-17 a call went to another device of theirs and four calls back heard busy) and the call screen; `Calls.kt` (channel `copper/call`) rings with the phone's
ringtone through an insistent notification on the "Incoming calls" channel (Android's
silent and do-not-disturb modes apply), in Android's call style with Answer and Decline
and a full-screen intent that shows the call over the lock screen; while talking it sets
the communication mode, the earpiece with the proximity sensor or the loudspeaker, and an
ongoing notification with Hang up. Not yet: Bluetooth headsets, Android's
ConnectionService (D-29 question 3).

**Video calls (Android)**: libjami leaves the camera to the app on Android. Its video
signals (GetCameraInfo, SetParameters, StartCapture, StopCapture) are answered by
`Video.kt` through JNI (`crates/copper-jami/shim/android_video.cpp`, adapted from Jami
for Android's `videomanager.i`); the Rust library's `JNI_OnLoad` forwards there (a cdylib
exports only Rust symbols), run when `CopperApplication` loads the library before Dart
starts. `init` (after libjami starts) adds the cameras, front first and the default.
Camera2 draws 1280×720 into the phone's own H.264 encoder (MediaCodec's input Surface),
as Jami for Android does; each packet goes to `capturePacket` (input `camera://<id>`,
with the turn the peer needs, as Jami computes it, SPS/PPS before each keyframe) and
libjami sends it as it is; its RequestKeyFrame and SetBitrate signals reach the encoder.
x264 (YUV_420_888 frames through an ImageReader to `captureFrame`) is only the fallback
for a phone without such an encoder: it managed 8 pictures a second at 1280×720, the
encoder 30 (2026-12-14). The encoder always makes H.264 (every Jami app offers it): a
call that settles on VP8 would get no picture from us. Our own picture is the same camera session's second output, a
Flutter `SurfaceProducer`: Dart turns and mirrors it unless the producer handles the
camera's transform (`handlesCropAndRotation`). The peer's video: `DecodingStarted`
becomes `CopperEvent::Video`, Dart asks for a texture (`sink`), and libjami scales each
frame straight into the producer's Surface (an `ANativeWindow`, RGBX; libjami turns the
frames upright itself). A peer adding video is answered in Rust with our camera as it is;
Flip films with the other camera into the same encoder, under libjami's one input, as on the
iPhone (libjami's own switch to the other `camera://` source blanked the peer's picture a
moment; it stays the fallback when the other camera lacks the size): each packet's turn
changes with the new camera's first picture (matched by timestamp; the encoder counts the
monotonic clock where the camera counts boot time), and our preview fades out until that
picture shows. A video call goes to
the loudspeaker. Both phones keep the screen on while the peer's video shows, and show a
picture sideways to the screen whole (a laptop's landscape picture on an upright phone),
filling the screen otherwise. Not yet: the camera while Copper is in the background (Android refuses
it), group video.

**libjami patches for both phones** (`mobile/libjami-patches/`, applied by `android/build.sh`
and `ios/build.sh` on a clean daemon tree): `0001-decoder-low-delay` decodes video without
frame threading, which held about 3 pictures back (the laptop's camera arrived behind on
the phones, 2026-12-14); `0002-legacy-remb-by-value` reads a peer's old REMB commands
(0x6803 slower, 0x7378 faster) by their value: libjami from before absolute REMB also says
17.0.0, so the phones took them for 27 and 30 kbit/s and held their video at the
200 kbit/s minimum with a desktop on Arch's libjami 20260917; `0003-legacy-sdes-reinvite`
offers an older peer (one that offered a single SDES crypto line) a single AES_CM_128 line
in our re-invites too: it receives with the first suite offered (AES_256) but always
answers AES_CM_128, so after a phone that answered a call turned its camera on, the
desktop could decrypt neither its picture nor its sound. Upstream does this only for the
caller, after its transport fallback. `0004-conversation-infos-lock-order`: `conversationInfos`
held a conversation's lock while taking the requests lock, `onSyncData` takes them the
other way round; a sync from another device during the app's refresh deadlocked the
conversation module (the iPhone sent and received nothing until restarted, 2026-12-17;
found with `watch_calls`' crash report). Upstream fixed the order in December 2026. `0005-hardware-encoder-restarts`: an
encoder that cannot change its bitrate live (VideoToolbox) was restarted at every step of
libjami's bitrate adaptation, about once a second while the bitrate climbed; each restart
starts a new stream, and the peer showed black, then a small picture (iPhone to the Jami
app on Android, 2026-12-17). It now restarts for a change of a quarter or more, at most
every 5 s (every 2 s for a drop of a third or more). Upstream restarts at every step. `0006-keyframe-until-first-picture`: until a first picture decodes, the
receiver asks the sender for a keyframe once a second (libjami asked only when hardware
decoding fell back). `0007-portrait-resolution-ladder`: libjami lowers the sent size when
the bitrate is low, from landscape ladders only; a portrait source (an upright phone sends
720×1280) got the 4:3 ladder and a letterboxed 640×480, the small picture at the start of
a phone's call until the bitrate allowed the full size (about 15 s). The patch matches the
long side and turns the result back to portrait (360×640 at the start bitrate; 2026-12-17). `0008-rtcp-checker-busy-loop` is upstream's 3de832625 (2026-11-24, after our
libjami): the audio RTCP checker woke while any RTCP list was non-empty, and nothing
drains transport-cc feedback, so from the first feedback it kept a core busy for the whole
call (found with the iPhone's thermal log: one thread at 0.99 cores in
`SocketPair::waitForRTCP`, thermal state serious after two minutes). Arch's jami-daemon
(20260917) has the same loop: desktop calls too.

**Calls with the screen off (Android)**: from Android 14 an app in the background gets
the microphone and camera only through a foreground service of those types, so
CopperService (`specialUse` the rest of the time) adds `microphone` and `camera` while a
call is on (`Calls.active` → `CopperService.call`), and drops them when it ends. Android
allows the call types only from the foreground, so they are taken while the call screen is
open.

**Diagnostics on the phones**: libjami's log is `jami.log` in the cache folder (on
Android also in logcat, which `adb logcat` reads from a release build); Copper's own
video lines are tagged `copper-video`. The iPhone writes `Library/Caches/copper-thermal.log`
(Thermal in AppDelegate.swift): every 30 s and at each change, iOS's thermal state (no
temperature is given to apps), Copper's processor use (1.0 = one core), the battery and
its drain since unplugged, the five busiest threads (`top=`, unnamed ones as `t<id>`; the
camera's queue and the main thread named by the code), and for a thread above half a core
its stack (`hot=name@pc,lr,…`, addresses without the slide: `llvm-symbolizer
--obj=<dSYM's DWARF/Runner>` on the build's `dSYMs/Runner.app.dSYM`). Read it with `afcclient --container <team>.io.github.zengardenlabs.copper.flutter get /Library/Caches/copper-thermal.log`.
First reading (2026-12-17, a video call on Wi-Fi): 1.35 cores, thermal state fair after a
minute and a half, serious after the call while charging.

**Video calls (iOS)**: as the paused SwiftUI app did it. libjami knows one camera,
`camera` (BGRA, 720×1280 portrait, 30 fps), added by Rust once libjami runs
(`copper-jami/shim/ios_video.cpp`); front or back is the app's choice (Flip), so libjami
never switches. `StartCapture`/`StopCapture` reach `Video` in `AppDelegate.swift` through
a C callback set at launch; each AVCapture picture (portrait, not mirrored) goes in with
`getNewFrame`/`publishFrame` and is also our preview, a `FlutterTexture` (Dart mirrors the
front camera). libjami encodes with VideoToolbox (`setEncodingAccelerated`: its x264 crashed on
the iPhone) and decodes in software (VideoToolbox pictures went back from the GPU for
the BGRA sink, and lagged). The peer's video: the shim's BGRA sink (`attachSink`),
copied once into a pooled pixel buffer (`copper_jami_sink_frame_into`) for a second
texture on every screen refresh (CADisplayLink). Swift reaches
these C functions through the copper_native plugin's header (the Linux build route does
not use the Runner's bridging header); `ios-rust` keeps `ios_video.o` when it trims the
archive. CallKit still shows an audio call; the Video button's choice waits for CallKit's
answer.

**Calls (iOS, audio)**: the same Dart, with `Calls` in `AppDelegate.swift` on the same
channel. libjami's CoreAudio layer (`coreaudio/ios/corelayer.mm`, VoiceProcessingIO) plays
and records the call and sets up the audio session, as in the paused SwiftUI app; its
default output (0) forces the loudspeaker, so `start` sets output 3 (the earpiece, or a
headset when one is on), and the speaker button is `overrideOutputAudioPort`. Ringing and
the call go through CallKit (`CXProvider`, one call, generic handles, not in Recents since
a tap there would do nothing): `incoming` reports the call (and a background task keeps
Copper running while it rings), `outgoing` asks a `CXStartCallAction`, `active` reports an
outgoing call connected, `ended` reports the call ended. Every answer goes through
CallKit, the app's button included (`answer` asks a `CXAnswerCallAction`), and Dart hears
`answer` once CallKit has activated the audio session (`didActivate`, or after 1.5 s), so
libjami's audio unit starts on an active session; libjami sets the same category and
mode itself. Mute goes both ways (`CXSetMutedCallAction`). If CallKit refuses a call
(Focus, blocked), the old way: the system alert sound (1005) every 2.5 s in the app, a
local notification with Answer and Decline outside it. While talking: the proximity
sensor (off on the loudspeaker), no screen lock, and `UIBackgroundModes: audio` keeps the
call going when the phone locks. Without push a call reaches the iPhone only while Copper
runs (open, the half minute after leaving it, a background refresh), and just after
opening it not always: libjami takes a moment to be found again, a message from the iPhone
makes it reachable at once (kept so until push, user 2026-12-14). VoIP push (PushKit)
needs a paid account. Not yet: the speaker chosen on CallKit's screen does not show in
Copper's, Bluetooth, video.

**Folders**: Application Support/jami (config in `config/`) and the cache's `jami`, as
the SwiftUI app does it.

**Restore**: Dart signs in with GitHub (device flow) and downloads the chosen
`<jami id>.copperbk`; Rust decrypts it (`copper-backup`) and adds the account
(`copper_jami::import_archive`).

**Ids**: Copper's id, `io.github.zengardenlabs.copper`, with `.flutter` added while the app grows,
so it installs next to Android 0.1.x.

**libjami on iOS** is `ios/build.sh`'s (`~/builds/copper-ios/jami`). `ios-rust` builds
`libcopper_mobile.a` (`aarch64-apple-ios`, with `ios/build.sh`'s clang wrappers and
`xcrun` stand-in; no LTO) holding Copper's crates, std and the shim, not libjami. The app
links with `-all_load`, so two Rust libraries clash: libjami's `libyrs.a` (yffi) is one.
The step writes a copy of `libyrs.a` next to ours without the objects ours holds
already (the same crates from the same rustc) and without its allocator shim, and drops
compiler-rt's C objects from ours, as `ios/build.sh libs` does from `libyrs.a`.
`plugins/copper_native/keep.c` refers to the bridge's entry points, which Dart looks up in
the app (`ExternalLibrary.process`), so the linker keeps them.

`ios-app` runs omarchy-apple-dev's `flutter/build.sh` (Flutter's iOS assembly on Linux,
release only) on the copy; it needs the Linux-hosted `gen_snapshot` its `setup.sh`
builds (a Dart SDK build, done on the build machine and copied into the laptop's Flutter
at `bin/cache/artifacts/engine/ios-release/gen_snapshot_arm64`). `COPPER_IOS_INSTALL=1`
installs with xtool.

## Building

`scripts/remote-build.sh mobile [bridge|rust|apk]` on the build machine, or
`mobile/tools/build.sh` there: `bridge` after changing `src/api` (brings back the
generated Dart and Rust), `apk` for `~/builds/copper-mobile/copper-flutter.apk`. The
headless emulator (`android/tools/emulator.sh`) runs the arm64 APK through its ARM
translation (the APK carries arm64 libraries only: with an x86_64 one Android
runs the app natively and finds no Flutter engine). `scrcpy --force-adb-forward` over an
SSH tunnel (ports 5037 and 27183) shows it on another machine.

**Files** (`send_file`, `download`, `Message.file`, `CopperEvent::Transfer`): pictures
show in the chat and come by themselves up to 50 MB as they scroll into view; other
files come on a tap and open in the share sheet (open in another app, save to Files).
Downloads go to `<files>/downloads/<conversation>/<file id>`, a place under the app's
folder that the app finds on its own: on iOS the folder's absolute path changes with
each install, so libjami's links in `conversation_data` go stale. A sent file is first
copied to `<support>/outgoing/<time>/<name>` (libjami links the file it sends; the name
is what the other side sees, `IMG_<date>_<time>.jpg` for a photo). A photo goes upright:
`upright_photo` (the `image` crate) turns its pixels as its EXIF orientation says and
writes a JPEG (at most 2560 px, quality 88) without the tag, since the desktop does not
read it and iOS's picker keeps it.

**Voice messages** (`lib/voice.dart`, `voice()` in Rust): a file named like audio
(`ogg opus oga m4a mp3 wav flac aac`) plays in the chat. Rust decodes it once with
libjami's FFmpeg (`crates/copper-jami/shim/audio.cpp`, from the SwiftUI app; iOS plays no
Ogg Opus) into `<cache>/voice/<id>.wav` and gives its length and 36 level bars;
`audioplayers` plays the .wav, one at a time, with the iOS session in `playback` (sound
with the ringer on silent). `record` records AAC .m4a, mono, 64 kbit/s, named
`audio_YYYYMMDD_HHMMSS.m4a` like Jami for Android. The desktop's transcript, a reply
starting with "📝 ", shows under its voice message and not on its own. Android's libjami
bundle carries FFmpeg's headers for this (`android/build.sh libs`).

**Names** come from libjami's stored vCards (`<account>/profiles/<base64 uri>.vcf`) and
`ProfileReceived`, then the name server: asked from Dart (`GET
https://ns.jami.net/addr/<id>`), not through libjami: there every `lookupAddress` ended in
state 3 (no answer) on the phones; the cause is not found yet, CA certificates for its
HTTPS client the likely one; a failed lookup is
asked again after 10 s, 30 s, then every 2 minutes. A contact request's `title` is the
sender's vCard name (libjami's `infosFromVCard`); a group's invitation carries `mode`.
The home screen has its own listener on the model: the Navigator keeps the page it
built first, so rebuilding the app alone does not redraw it.

**New chat** (`lib/find.dart`, `screens/new_chat.dart`): a username goes to the name
server from Dart (`GET https://ns.jami.net/name/<name>`, for the same reason as above), a
40-hex Jami ID is taken as it is (the name server answers `addr`), `gh:<login>` reads GitHub's public API without a login
(the user's id, their gists, the `copper.json` or `joma.json` file; its `github_id` must be
the user's), as `crates/copper/src/github.rs` does. **Add** is `add_contact` (libjami's
`addContact`: the one-to-one conversation exists at once and the request is sent). The phone does not keep the desktop's GitHub pin. **New group** is `new_group`:
`startConversation`, the title in its infos (members' names when none is typed, so the
list never takes it for a one-to-one chat), then `addConversationMember` for each.

**libjami's log** (2026-12-17): the app writes it to `jami.log` in its cache folder
(`Library/Caches/jami` on iOS), started again past 5 MB. On an iPhone it can be read over
USB with `afcclient --container <signed bundle id>` (`get /Library/Caches/jami/jami.log`);
on Android only from a debug build (`adb shell run-as`; a release build keeps it private).
**Stuck daemon calls** (2026-12-17): on the iPhone, libjami twice stopped answering (no
send, no account import, while its network went on): one call blocked inside it, and the
others queued behind it until Flutter's workers were all waiting. `copper_jami::watch_calls`
writes a call stuck 15 s to `copper-stuck.log` (cache folder) and stops the app after 60 s,
so iOS keeps a crash report with every thread (`idevicecrashreport -k -e -f Runner <dir>`).

**Several accounts** (2026-12-17): `CopperModel.all` keeps every account's chats by
`<account>/<conversation>` (two accounts on the phone that talk to each other share the
conversation id); `chats` is the one in use's. A chat is asked for its latest
messages once: libjami hands each message to a client once (`loadedHistory_`), so asking
again returns the next older ones (switching accounts went further back each time).
Another account's calls, requests and notifications wait until it is in use. Contacts'
names and pictures come from every account's `profiles/` (`names()`), the newest copy of
each: a contact sends a new profile to one account's device before another's.

