# Decisions

## Proposed

- D-40 Agents are the reader's own: each has a Jami account on one computer and thinks with
  an AI provider of that computer (Claude Code, or a local server; no keys kept). It answers
  only its owner, reads and writes messages, and opens no files. @copper stays the feed's
  editor and may give topics to other agents. A pill enters the feed with two independent
  sources only. (Answers of the sixth and seventh rounds, "Agents in Copper".)

- D-39 The interface follows the page "Copper, screen by screen" (user's answers,
  2026-12-29): fifteen colour roles worked out from a theme's palette with a contrast of at
  least 4.5, Copper's own theme for new installs (the desktop's stays for who had it),
  Inter and Space Grotesk, square areas with slanted avatars and main buttons, no rounded
  option. Built on the branch `dev`; it becomes a pull request once the user has tried it.
- D-36 The desktop links Copper's own libjami (the phones' commit and patches) instead of
  Arch's `jami-daemon`; D-1 then no longer shares files with the Jami app on the same
  machine. (Diego, 2026-12-17; discussion 2026-12-17-desktop-libjami, needs dzanaga.)
- D-14 Presence: Jami's reachability is a faint dot; Copper users exchange active/away
  (full green dot, "active now", "away since", "seen"); invisible sends nothing.
  (User, 2026-10-28.)
- D-15 No shell plugin: Copper lives in the system tray (StatusNotifierItem) with a status
  dot; the panel is a compact floating window under the bar; a banner offers pinning,
  Super+Alt+M and start at login. (User, 2026-10-29.)
- D-16 The repository is public; pre-releases are installed with mise from GitHub
  releases. (User, 2026-10-29.)
- D-17 A contacts tab beside the chats: quick buttons (message, call, video, share,
  file), star to the top, drag to reorder (contacts freely; chats among the starred,
  the rest by latest message), block = Jami's ban, unblock = addContact. Deleting a chat
  keeps the contact (only removeConversation); removing a contact is a separate action.
  Replaces D-13's "delete for good". (User, 2026-10-29.)
- D-18 Your devices are devices linked to one Jami account (not accounts tied by Copper):
  a "you" group in Contacts and a devices page (link with jami-auth PIN/QR, rename,
  revoke); sending to all devices through Notes to self, to one device with a Copper
  message naming it; screen and remote control only between your own devices, asked
  once per device; delivery relies on Jami's sync, measured first; contacts see one
  sum of your devices unless you show them per contact; agents get their own account,
  not a linked device, and talk through ACP. Devices before multiple accounts.
  (User, 2026-10-30, `docs/discussions/2026-10-30-devices.qmd`.)
- D-19 Copper's share asks what to share (a screen or one window, with thumbnails) and
  shows the sharer a live preview; the viewer zooms, pans, follows the pointer and goes
  full screen. Window capture needs `hypr-capture` vendored with a toplevel source.
  F11 = full screen. (User asked for zoom, full screen, the choice and a preview,
  2026-10-30.)
- D-20 The interface is restyled on a foundation built first: a `ui` module with
  tokens and components, Copper's own SVG icons (line, square ends) instead of Nerd Font
  glyphs, `render.rs` split by view. The look: a numbered tab strip on top, tiled panels
  with gaps (the focused one in the accent), 4 px corners, bubbles, three header actions
  and a menu, no top bar or status line, compact, the terminal font, one colour per
  person. Shell and conversation first, other views next. Then: updates and channels,
  replies / reactions / edit, picture viewer, call overlay, settings page,
  transcription, GIFs. Development versions `0.5.2.devN` until a stable release is
  asked for. (User, 2026-11-16, `docs/discussions/2026-11-16-interface.qmd`.)
- D-21 The person sharing draws too: the overlay on the shared screen takes the pointer
  while a tool is on (a right click gives it back), strokes go to viewers on the
  share's drawing channel; a screenshot of a share is saved in `~/Pictures/copper` and
  sent to the conversation. (User asked, 2026-11-17.)
- D-22 Defaults taken without an answer, open to change: updates through mise with a
  stable channel by default; transcription on click, local (whisper.cpp), never a
  cloud engine unless chosen; GIFs from a local folder, no online search; settings as
  a page; rounded corners and the version in the tab strip as settings (user asked).
- D-23 Folder sync: Syncthing over Jami tunnels, Copper's own Syncthing instance, your own
  devices first, contacts next; a folder shared in a conversation syncs with its
  members; agents later; the folder list is part of the GitHub backup. For now no size
  limit on any path: Copper shows which path each connection takes (relayed, Tailscale,
  local, direct) with a warning on relays, and every contact and device gets a
  connection-info view. Sync is meant for direct paths; a self-hosted server (e.g.
  OpenCloud) for the rest is to be explored. (User, 2026-11-27,
  `docs/discussions/2026-11-24-folder-sync.qmd`.)
- D-24 GitHub in Copper: one GitHub App (gists, contents on `copper-backup` only, device
  flow, no server), `gh` used when logged in; no token kept except for automatic
  backups (keyring); one "Connect GitHub" with two switches (badge, backup); the badge
  from a public `copper.json` gist and an `X-COPPER-GITHUB` vCard line; adding by `gh:name`;
  encrypted account archives (one password) in a private repo, restore and "add this
  machine" on the first-start screen; every step with its `copper` command, passwords
  only in Copper's window. Order: backup/restore with `gh`, the App (device flow),
  restore from GitHub on Android, restore screen, badge, automatic backups. Open: re-checking and removal with several accounts (8),
  adding a machine while the old one works (13). (User, 2026-11-26,
  `docs/discussions/2026-11-26-github.qmd`.)
- D-25 copper for Android starts as Jami Android reskinned (name, icon, palette, font, icons,
  words; id `io.github.zengardenlabs.copper`), built from pinned sources with an overlay and
  patches, no push (a background service), English only, arm64, debug-signed. copper's
  own screens later. (Claude, 2026-11-27, to revisit after the phone test,
  `docs/design/07-android.md`.)
- D-26 Voice and video messages play inside Copper: sound through mpv (no window), video
  frames decoded by ffmpeg and drawn in the chat, one clock for both; subtitles from the
  transcript spread over the speech stretches the engine reports (no per-word times);
  transcription automatic, superwhisper when it works offline. (User, 2026-11-27:
  "stile dell'app Android … play embedded … stile telegram … sottotitoli".)
- D-32 copper for iOS is Copper's own SwiftUI app on libjami (not Jami iOS), built on Linux:
  libjami with clang, xtool's SDK and stand-ins for Xcode's tools (`ios/`), the app
  installed with xtool; same id as Android (`io.github.zengardenlabs.copper`, for now); free Apple
  account until the app is good for daily use; first milestone: restore from GitHub, the
  chat list, text messages. Starts now, in step with Android. (User, 2026-12-03,
  `docs/discussions/2026-12-03-ios.qmd`.)
  **Paused 2026-12-12 (D-34): only the Flutter app is developed.**

- D-27 The feed (discussion 2026-12-03-feed): one agent, @copper, with its own Jami account
  per owner on the desktop, pinned in Chats with a board of buttons; channels are
  conversations @copper starts with its owner; cards are text messages with a JSON last
  line; the algorithm is the recipe (prompt plus structured fields, models by role,
  learned lines from reactions, undo). Models through Claude Code headless (`claude -p`,
  a model per call), not ACP. Feed is the second tab, icon C. (User, 2026-12-03.)
- D-28 Reddit without its API key is refused from some places: those sources become web
  searches; Copper does not pose as a browser. (2026-12-03.)

- D-29 One phone app (discussion 2026-12-04-mobile-flutter, answered: all agreed but question 6, the app id): Flutter screens for
  Android and iOS on Copper's Rust crates (shared with the desktop, through
  flutter_rust_bridge); calls, video, push and background as small native plugins; iOS
  built on Linux with omarchy-apple-dev's Flutter route. (User, 2026-12-04: same crates,
  one interface. Answered 2026-12-09.)

- D-30 News and stories (discussion 2026-12-08-timeline, answered): two sizes, news and
  stories (no separate reports): a story is a dated timeline that grows, from a channel,
  a followed topic, a question researched or a channel's week; old items never appear as
  news, they join stories as late finds; undated items are posted with "mark as outdated"
  until we know how many are old; a week is the default window. (User, 2026-12-08.)
- D-31 One look on desktop and phone (discussion 2026-12-08-timeline, question 15): square
  corners on both, with a setting to try rounded ones (the phone follows the desktop's).
  (User, 2026-12-08.)
- D-35 Desktop video is GPU-encoded (libjami's `encodingAccelerated`) when the camera's
  size is a multiple of 8, in software otherwise and for a portal screen share; Copper sets
  it before each call and share. Arch's libjami (20260917) sends nothing from the GPU for
  other sizes; the check can go once a libjami with upstream's fix (2026-11-16) ships.
  (Diego, 2026-12-14: "run hardware encoding if camera is supported and use software
  encoding as fallback".)

## Decided

- D-1 Copper is a Jami client: libjami in process, same data as the Jami app, one at a time.
- D-2 The Copper desktop share runs gliff's pipeline (crates as libraries) over a Jami
  service tunnel; the gliff app is never spawned. (User, 2026-10-25: reimplement the
  technique, do not tunnel gliff.)
- D-3 The handshake rides in-call messages (`application/x-copper-desk+json`).
- D-4 Fallback is Jami's portal screen share, on no `Hello`, a decline or 15 s of silence.
- D-6 View-only desktop share for now; remote control and clipboard later.
- D-7 Licence GPL-3.0-or-later (Copper links libjami, GPL-3).
- D-8 Closing the window hides it on `special:copper`; Copper quits only on Ctrl+Q or
  `copper quit`. (User, 2026-10-25: open it once, it stays in the background.)
- D-9 Received files go to `~/Downloads/copper/`, by themselves up to 50 MB. (User,
  2026-10-25; limit raised from the Jami app's 20 MB, 2026-11-24; set to 50 MB in the
  files view discussion, 2026-12-01.)
- D-10 The VA-API tier stays, opt-in only (`COPPER_VIDEO=va`), and never on the GPU that
  drives the screen without asking.
- D-11 Desktop share without a call: the handshake as account messages, the viewer
  asked first; peers without Copper get a call with the microphone off. (User, 2026-10-25.)
- D-12 No `copper quick` window, no quick messages under the bar chat: the bar panel is
  the quick way in. (User, 2026-10-25.)
- D-13 Removing a contact only hides it in Copper (`removed` in quick.toml); deleting for
  good is a second step from the removed list (removeContact without ban, then
  removeConversation). (User, 2026-10-25.)
- D-33 The app is called **Copper** (was Joma): repo `zengarden-labs/copper-messenger`,
  folder `copper-home/copper-messenger`, every name in code, docs and tools; app ids
  `io.github.zengardenlabs.copper` (Android, iOS, Flutter `.flutter`), everything under
  zengarden-labs. Old names are still read (messages, cards, backups, gists, profile
  lines, config folders) until every device runs Copper, then dropped. (User,
  2026-12-11: "abbiamo deciso per il nuovo nome dell'app e lo chiameremo Copper";
  transition rather than clean break; "everything under zengarden-labs".)
- D-34 The phone app is the Flutter app (`mobile/`, D-29) on Android and iOS, and only it is
  developed; the native SwiftUI app (`ios/app`, D-32) is paused. Its libjami build
  (`ios/build.sh`) and its native code (calls, audio, video) stay as the source of the
  Flutter app's iOS side. Diego is responsible for the phone app. (Diego, 2026-12-12: "the
  ios native app is paused. only flutter".)
- D-37 One repository and one desktop app for Linux, macOS and Windows (GPUI on all
  three): `crates/copper` never calls the operating system directly but goes through
  `crates/copper-platform` (one API; `linux.rs`, `macos.rs`, `windows.rs`), and
  `copper-desk` keeps its portable side (handshake, viewer, ink, sources) apart from each
  system's capture. What is built for one desktop reaches the others; what a system lacks
  answers "not available here" instead of breaking its build. Each platform's libjami
  build sits beside the app's (`android/`, `ios/`, `macos/`, later `windows/`), all on
  `android/jami.env` and `mobile/libjami-patches`. Releases may be tagged per platform
  (`desktop-v…`, `android-v…`); the code stays one. (dzanaga with Diego, 2026-12-21;
  design note `docs/design/13-platforms.md`.)
