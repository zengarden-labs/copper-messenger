# Copper

Copper is a messenger for [Omarchy](https://omarchy.org) (Arch Linux with Hyprland). It is a
client for [Jami](https://jami.net), written in Rust with [GPUI](https://www.gpui.rs): the
same network, accounts and history as the Jami apps, so a Copper user talks to anyone on
Jami (Linux, Windows, macOS, Android, iOS).

It is a pre-release: it changes often. It runs on Omarchy, and on macOS built from source
(a first build, `docs/design/13-platforms.md`); Windows comes later, from the same code.

![A conversation](docs/screenshots/chat.png)

## Why

Jami has no central server and needs no phone number or e-mail: an account is a key pair
on your devices, and messages, calls and files go from device to device. Copper was written
to have that as a native app on Omarchy, in its look and with its keys, living in the bar
like the rest of the desktop. It then added what Jami does not have between your own
machines and the people you work with: sharing a screen with readable text, keeping folders
in sync, backing up accounts, finding people by their GitHub name.

## What it does

**Messages.** Conversations and groups, requests, replies, reactions, edits and deletes
(Jami's own, so the Jami apps show them), files and pictures (paste, drop or pick; received
files download by themselves), voice and video messages recorded and played in the
conversation, emoji, GIFs from a local folder, YouTube links with their title.

**Calls and desktop share.** Audio and video calls. Between two Copper users the desktop is
shared through [gliff](https://github.com/omacom/gliff)'s pipeline (screen or window capture,
4:4:4 H.264 on the GPU, sharp text), with or without a call; the viewer can zoom, follow the
pointer, point with a laser and draw on the sharer's screen. With anyone else Copper falls back
to Jami's own screen share.

**Your devices.** One account on several machines (Copper or the Jami app). Link a new device
with a code or a QR code, rename or revoke devices, see how each one is connected (direct,
local network, Tailscale or relayed).

![Devices](docs/screenshots/devices.png)

**Folder sync.** Folders kept the same on your devices and shared with contacts or a whole
conversation, through [Syncthing](https://syncthing.net). The owner writes and members
read, unless the owner lets them write; conflicts are shown with "keep this" and "keep the
other"; old versions stay 30 days. Files sent in a conversation can also land in a folder per
member, sorted into images, audio, video and documents.

![A shared folder](docs/screenshots/files-trip.png)

**GitHub.** Optional, for three things:
- *identity*: a public gist lists the Jami accounts you choose, so contacts see
  "✓ github.com/you" and others can add you as `gh:you`;
- *backup*: your accounts, encrypted with your password, in a private repository
  `copper-backup`, by hand or once a day (the password then stays in the system keyring);
- *restore and add a device*: a new machine (or the Android app) signs in with GitHub, picks
  the account and types the password; your other devices show it as a new device to keep or
  revoke.

Copper uses your `gh` login when there is one, or its own GitHub App (sign in with a code),
which may only write that gist and that repository.

![Your account](docs/screenshots/accounts.png)

**Transcription.** Voice and video messages are transcribed with
[Superwhisper](https://superwhisper.com). New ones are transcribed as they arrive, one at a
time; older ones when you click **cc**. The words show under the message (long ones folded
to a line) and stay in Copper's cache. Settings → audio:
- *engine*: Superwhisper only while it is set to work offline (the default, so voice
  messages stay on the machine), Superwhisper in any mode (a cloud mode sends the audio
  out), or off;
- *this device*: transcribes for itself (the default), **for all my devices**, or not at
  all. Set one always-on machine to "for all my devices": it transcribes every
  conversation's new voice and video messages without them being opened and sends the
  words to your other devices that are on. The settings page lists your devices that run
  Copper and what each one does (they tell each other every half hour); while one transcribes
  for all, the others wait three minutes before doing a new message themselves;
- *my voice messages*: your own voice messages carry their transcript, sent as a reply
  that starts with 📝, so any Jami app shows it; Copper shows it under the message. With an
  always-on machine this also works for voice messages sent from the phone.

From the command line: `copper transcribe <to> [n]` and `copper transcription
[self|all|off|send|nosend]`.

**Watching together.** Search YouTube from a conversation and watch a video together: each
person plays it in their own mpv, kept in step, and play, pause and seek are agreed by vote.

**Contacts and presence.** The people you were last in touch with first, with what you did
(messages, calls) and quick chat and call. Copper users see whether the other is active or
away; you can be invisible.

![Contacts](docs/screenshots/contacts.png)

**Draw and Turtle!** Draw your avatar on a pixel grid (8 to 128 cells, pen, fill, line,
circle, undo). Beside it, Turtle!: Logo's turtle with Scratch-like blocks (repeat, if,
expressions such as `forward i * 2`), with examples from a square to a golden sunflower.

![Turtle!](docs/screenshots/turtle.png)

**In the bar.** An icon in the Omarchy bar with a status dot. A click or Super+Alt+M drops a
compact panel under the bar, the same layout as the phone, which pops out to a window.
Closing the window keeps Copper running.

<img src="docs/screenshots/compact-chat.png" width="320" alt="The compact panel">

**Command line.** Almost everything has a `copper` command that talks to the running app:
`copper send`, `copper send-file`, `copper call`, `copper share`, `copper sync …`, `copper backup`,
`copper files`, `copper turtle`, … (`copper --help`). They print JSON with `--json`. Passwords and
approvals are never taken on the command line: Copper asks in its window.

**Android (early).** `android/` builds Copper for Android from Jami Android's sources with
Copper's look, Omarchy's themes (or the desktop's theme, followed live) and restore from the
GitHub backup. It is built and tried in an emulator; it is not released yet.

**iOS (started).** `ios/` builds libjami for the iPhone on Linux (no Mac) and Copper's own
SwiftUI app, installed with xtool. It starts libjami on an iPhone; the screens come next.

## How it works

- **libjami in the process.** Copper does not talk to a separate daemon: it links libjami (the
  Jami daemon library, Arch's `jami-daemon` package) through a small C++ shim with one JSON
  call entry and one JSON signal callback (`crates/copper-jami`). So Copper and the Jami app
  cannot run on the same account at the same time; Copper pauses while the Jami app runs.
- **Interface.** GPUI, the toolkit of the Zed editor. Colours come from Omarchy's current
  theme and follow it when it changes; the font is your terminal's.
- **Between Copper users** extra features travel as Jami messages of their own types
  (`application/x-copper-…+json`), which other Jami clients ignore, and as Jami service tunnels
  (peer to peer, through Jami's connection with its TURN relay as the fallback).
- **Desktop share** (`crates/copper-desk`): gliff captures the screen or a window, encodes it
  as two H.264 streams for full 4:4:4 colour (gliff's Vulkan and VA-API pipeline when the GPU
  allows it, VA-API alone or the CPU otherwise) and streams it over a Jami tunnel that only
  the peer can open.
- **Folder sync** (`crates/copper-sync`): one Syncthing per account, listening only on the
  machine, with its discovery and relays off. Its devices reach each other through Jami
  tunnels, so there is nothing to configure and no Syncthing server involved.
- **Backups** (`crates/copper-backup`): Jami's account archive (keys, contacts, devices, not the
  history, which comes back from your other devices and contacts) encrypted with Argon2id and
  ChaCha20-Poly1305. The format is documented in `docs/design/09-backup.md`.
- **Android**: Jami Android at a pinned revision, with an overlay and patches (`android/`),
  so the network code is Jami's.

The design notes are in [docs/design](docs/design), the manual and the change log in
[docs/FEATURES.md](docs/FEATURES.md).

## Install

On Omarchy (or Arch with Hyprland, x86_64):

```sh
curl -LsSf https://raw.githubusercontent.com/zengarden-labs/copper-messenger/main/install.sh | sh
```

The script installs `jami-daemon`, `syncthing` and `mise` with pacman (asking for your
password), then the latest Copper release with mise. Read it first if you prefer:
[install.sh](install.sh).

By hand, the same steps:

```sh
sudo pacman -S --needed jami-daemon syncthing mise
mise use -g --minimum-release-age 0s github:zengarden-labs/copper-messenger
copper
```

(`--minimum-release-age 0s`: without it mise skips releases younger than a few days.)

At its first start Copper adds itself to the app launcher and offers to pin its icon in the
bar, bind Super+Alt+M and start at login. It checks for new releases and updates itself
through mise (settings → about; pre-releases only if you ask for them). Quit the Jami app
first if it uses the same account.

Optional: `gh` (backups and the GitHub badge with your own login), Superwhisper
(transcription), `mpv` and `yt-dlp` (watching together, YouTube search).

## Build

Needs Arch's `jami-daemon` (libjami and its headers), `jsoncpp`, `ffmpeg`, and what gliff
needs (Vulkan loader, libva, mesa). Then `cargo build --release`; the binary is
`target/release/copper`. `scripts/install.sh` builds and installs it in `~/.local/bin`.
The Android build is described in [docs/design/07-android.md](docs/design/07-android.md),
the iOS build in [docs/design/08-ios.md](docs/design/08-ios.md).

## Keys

| Keys | |
|---|---|
| Ctrl+1 … 4 | chats, contacts, files, settings |
| Alt+J / Alt+K | next / previous conversation |
| Ctrl+N | add a contact (Jami username, ID or `gh:<GitHub name>`) |
| Ctrl+K | filter conversations |
| Ctrl+Shift+C / V | audio / video call |
| Ctrl+Shift+A / E | answer / hang up |
| Ctrl+Shift+S | share your desktop (or stop) |
| Ctrl+. , Alt+1…9 | quick messages |
| F1 | every key |

## Planned

- Remote control and clipboard during a desktop share (gliff's input).
- Sending to your own devices: files, pictures and the clipboard, to all of them or one.
- Agents with their own Jami account, run on your machine through ACP (Claude Code, Codex).
- Android: Copper's own screens instead of Jami's, notifications through your always-on
  machine instead of a push service, watching a desktop share, folder sync.
- iOS: restore from GitHub, the chat list and text messages first (D-27).
- Packages: release builds on GitHub Actions and an AUR package.

## Licence

GPL-3.0-or-later ([LICENSE](LICENSE)), as Jami's daemon and Android app require. Code from
gliff is MIT ([LICENSE-gliff](LICENSE-gliff)); see [THIRD_PARTY.md](THIRD_PARTY.md) for the
rest.
