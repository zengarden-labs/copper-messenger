# Copper plan

Copper is a Jami client for Omarchy, and on macOS (Windows later: one desktop app, D-37): a native
Rust/GPUI interface on the Jami daemon (libjami, in process), on the same network, accounts and history as the Qt client. Between two Copper users on
Hyprland it adds a desktop share built on gliff's streaming pipeline; with anyone else it falls back
to Jami's own screen share.

## Architecture

| Crate | Role |
|---|---|
| `copper-jami` | libjami in process: a C++ shim with one JSON call entry and one JSON signal callback; typed calls and `Event`s in Rust |
| `copper-theme` | Omarchy's current `colors.toml` as a GPUI palette, with a fallback (Tokyo Night) |
| `copper-desk` | Copper desktop share: signalling over in-call or account messages (share without a call), gliff's capture → split → H.264 pipeline on the sharer, decode → BGRA on the viewer, carried over a Jami service tunnel; plus the Jami portal fallback |
| `copper-quick` | Quick Messages config and the socket protocol (CLI) |
| `copper-platform` | What the app asks of the system, one API with `linux/`, `macos/`, `unsupported/` (Windows) behind it: folders, open, trash, notifications, keyring, idle, window, tray, processes (D-37, `docs/design/13-platforms.md`) |
| `copper` | The GPUI app and the CLI (`copper`, `copper send`, `copper share`, …); never calls the system directly |
| `macos/` | libjami for macOS (`macos/build.sh`: the phones' daemon and patches, built natively on a Mac) |
| `android/` | copper for Android: overlay and patches on Jami Android (not a crate) |

Design notes live in `docs/design/`. Decisions are in `docs/DECISIONS.md`.

## Milestones

| | What | State |
|---|---|---|
| **J0** | libjami bridge; accounts, contacts, conversations, messages; the GPUI shell with the Omarchy look | built |
| **J1** | Calls: place, answer, hang up, mute; remote video through daemon sinks | built; audio calls and remote video verified (the 0.2.0 fix of `docs/crashes/2026-10-25-remote-video-sink-abort.md`) |
| **J2** | Quick Messages plugin: contacts (pinned, unread, online), a quick chat with call / share / file buttons in the Omarchy bar; the CLI | built; installed on zoma; chat, presence and share-from-CLI verified between test profiles |
| **J3** | Copper desktop share (gliff pipeline over a Jami tunnel) with fallback to Jami screen share | verified between two profiles: 4:4:4 at ~55 fps (1280x800, Intel encode and decode); GPU tiers and `copper probe`; fallback not yet tested. 0.4.0-rc.6: screen or window picker with thumbnails, live preview, source change while sharing, viewer zoom/pan/follow/full screen (verified in the nest, CPU encode) |
| **J4** | Packaging: icon, desktop entry, `scripts/install.sh` (local or SSH), Hyprland binding; later a PKGBUILD | install script and launcher done; omatwin paused (development) |
| **J5** | Remote control (gliff input), clipboard, multi-output picker, file transfer UI, group calls | files: send and receive done (verified between test profiles); the rest planned, remote control and clipboard next |
| **J6** | Living in the bar: a tray icon (StatusNotifierItem) with a status dot instead of a shell plugin; the compact panel under the bar (a floating window), pop-out to the full window and back; Super+Alt+M; start at login (systemd user unit) and in the tray; the setup banner | built (0.4.0-rc.1): `docs/design/05-tray-and-panel.md`; tray, panel, hidden start verified in the nest |
| **J7** | Settings and management: settings view (`config.toml`), contacts page (nicknames, block, requests), clear / delete chats, profile, devices (link, revoke), backup | contacts tab, block, stars, drag order and deleting chats without the contact built in 0.4.0-rc.3; the rest proposed |
| **D1** | Your devices: the delivery test with two linked devices; the "you" group and devices page; link (jami-auth token, QR), rename, revoke | built in 0.4.0-rc.4; delivery through a second device tested (D-18) |
| **D2** | Sending to your devices: files, images, clipboard; to all (Notes to self) or one (a Copper message naming it) | planned |
| **D3** | What contacts see per device: the sum by default, per-device for chosen contacts, invisible devices | planned |
| **D4** | Screen between your devices, then remote control (portal RemoteDesktop) | planned |
| **D5** | Agents through ACP: an agent account per machine, marked as yours; first use: @copper and the feed of agent-run channels (discussion 2026-12-03-feed) | @copper and the feed built in 0.6.0.dev1 (desktop, Claude Code headless); ACP agents later |
| **J8** | Multiple accounts: switcher, all connected, add / import / link / remove, combined bar status | switch, add, link, remove built in 0.4.0-rc.5; notifications from all accounts, import, combined status proposed |
| **J9** | Packaging: public repository, pre-releases installable with mise (`github:zengarden-labs/copper-messenger`); later GitHub Actions builds, AUR `copper-messenger-bin` (updates with `omarchy update`), the Omarchy repository | mise pre-releases from 0.4.0-rc.1; moved to zengarden-labs and documented for others, `install.sh` (pacman + mise) on 2026-12-01; the rest proposed |
| **U0** | Interface foundation: `ui` module (tokens, icon, button, row, input, menu, badge), own SVG icons, `render.rs` split by view, borders derived from background and foreground; a script that screenshots every view in the nest. Nothing looks different | in progress (0.5.2.dev0): icons, border token, `render/` split done; components, tokens and `scripts/shots.sh` done with U1 |
| **U1** | Restyle of the shell and the conversation: tab strip on top, tiled panels, bubbles, one composer field, empty states, onboarding, the tray panel | built (0.5.2.dev1), verified in the nest |
| **U2** | Restyle of the other views: calls, contacts, devices, accounts, agents, settings as a page, share picker, stage toolbar, watch-together panel | settings page, rounded boxes, contact rows built (0.5.2.dev3); the call panel, picker and stage toolbar keep their layout with the new buttons |
| **U3** | After the restyle, in the user's order: update notice, one-click update and stable / dev channels; replies, reactions, edit and delete; picture viewer; incoming-call overlay and floating call bar; transcription; GIFs | planned |
| **U4** | Sharer's laser and pen on the shared screen (the overlay takes the pointer), screenshot of a share into the conversation, `copper draw` | built in 0.5.2.dev2; verified in the nest between two profiles (pen, laser, right click, screenshot received by the viewer; CPU video) |
| **U5** | Updates: release check, notice, update through mise and restart, stable / pre-release channel | built in 0.5.2.dev4; the notice verified with `COPPER_RELEASES_URL`, the mise install not yet (needs a newer release) |
| **U6** | Replies, reactions, edit and delete (Jami's own: `sendMessage` flags 0 with a parent, 1, 2; `ReactionAdded` / `ReactionRemoved` forwarded by the shim) | built in 0.5.2.dev5, verified in the nest on one profile (the peer was offline: not yet seen arriving on the other side) |
| **U7** | Picture viewer; incoming-call overlay and the call bar | built in 0.5.2.dev6 / dev7; viewer, overlay and answering verified in the nest; the bar floating over video not yet seen (no camera in the nest run) |
| **U8** | Transcription of voice messages (whisper.cpp local, superwhisper by choice) | built in 0.5.2.dev8; the flow verified with a stand-in `whisper-cli`; to try with whisper.cpp installed |
| **U9** | GIFs from a local folder, filtered by name | built in 0.5.2.dev9, the picker verified in the nest |
| **A0** | copper for Android: Jami Android with copper's name, icon, palette, font, icons and words, built from pinned sources with an overlay and patches (`android/`, `docs/design/07-android.md`) | built (0.1.0.dev1); verified in an emulator (account without username, chat and request between two local accounts, notification); to try on the phone |
| **P** | One Copper on every device (discussion `2026-11-27-one-joma`, the board's Platforms section): P1 the phone looks like 0.5.2; P2 the daily bar on the real phone; P3 compact desktop = phone layout; P4 Copper's own list and conversation on Android; P5 push through the always-on device; P6 the desktop share viewer on Android; P7 iOS | P1 built (Android 0.1.0.dev2), themes (A2) and restore (A1) in 0.1.0.dev3; P3 (the tabs along the bottom of the compact panel) in 0.5.3.dev7, not yet seen on screen; P7: libjami built for iOS on Linux and started on the iPhone in a test app, 2026-12-03 (discussion `2026-12-03-ios`, D-32); `ios/` builds libjami and the app (`docs/design/08-ios.md`), first milestone on the iPhone (restore from GitHub, chat list with names, text messages), then the bottom bar, contacts, settings and Omarchy's themes, pictures and files, voice messages, audio and video calls; D-29 moves the phone screens to Flutter: `mobile/` started 2026-12-09 (`docs/design/12-flutter.md`): libjami linked statically into the Rust bridge, restore from GitHub, chat list with names, conversation; a restored account sent and received messages on the Android emulator and on the iPhone (built on Linux with omarchy-apple-dev's Flutter route): D-29's first step done, 2026-12-09 |
| **A1** | copper for Android: restore from GitHub (device flow, the shared backup format), after the desktop backup and the GitHub App (D-24, discussion question 20) | built (0.1.0.dev3); decrypt and import verified in the emulator; the sign-in waits on the app's device flow |
| **A2** | copper for Android: Omarchy's themes at runtime, following the desktop's (discussion 2026-11-27-one-joma, questions 3 and 9) | built (0.1.0.dev3), verified in the emulator |
| **M1** | macOS: the desktop app on a Mac (D-37): `copper-platform` with `macos/`, `copper-desk` split (portable side, Linux capture), `setup/` per system, libjami built natively (`macos/build.sh`), menu bar icon, Keychain, LaunchAgent; then an app bundle, UserNotifications, screen sharing with ScreenCaptureKit; Windows next from the same code (`docs/design/13-platforms.md`) | built 2026-12-21 on branch `macos`: the app builds and links on macOS, all tests pass, it starts in a test profile and answers `copper` commands; Linux and Windows still check (`scripts/check-platforms.sh`); not yet tried with an account, messages or calls |
