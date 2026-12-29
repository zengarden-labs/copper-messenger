# copper for Android

A first sideloadable APK (0.1.0.devN, arm64) so copper is on the phone too: same name,
icon, colours, font and words as the desktop, the same Jami network and accounts.

## Architecture

```
android/jami.env       Jami Android + daemon revisions (pinned, like gliff's crates)
android/build.sh       fetch → ~/builds/copper-android/src, copy → work/, overlay, patches, gradle
android/overlay/copper/  res/: icon, font, styles, strings (a flavor's res wins over main's)
android/patches/       small diffs to Jami Android's sources (application id, defaults)
android/tools/         svg2vd.py (assets/icons → vector drawables), brand.py (palette,
                       font aliases), mkpatch.sh (work-tree edits → a patch)
```

The app is **Jami Android with copper's skin**: its daemon (libjami and contribs, built
by its CMake for `arm64-v8a`), its service layer (`libjamiclient`: accounts,
conversations, calls, files) and its screens, rebranded. Nothing of Jami Android is
copied into the repository; the build copies the pinned sources to
`~/builds/copper-android/work`, lays the overlay over them and applies the patches. The
overlay is added as the `noPush` flavor's resource folder, so each file names only what
it changes. The APK ends at `~/builds/copper-android/copper-<version>.apk` (for example `copper-0.1.0.dev2.apk`).

- **Identity:** `applicationId io.github.zengardenlabs.copper` (installs beside the Jami app,
  own data), name `copper`, the j icon (adaptive, with a themed-icon layer), the j in
  white as the notification icon.
- **Look (0.1.0.dev2, the desktop's 0.5.2):** the Omarchy theme of the machine that
  builds it (`~/.local/state/omarchy/current/theme/colors.toml`, or
  `COPPER_ANDROID_THEME=<colors.toml>`; the desktop's fallback, Tokyo Night, without one),
  read by `brand.py` with the desktop's roles: flat fills, hairlines, your bubbles
  `sent` (a little accent), theirs the panel's fill, icons in the bright text colour,
  a chosen filter as the selection's fill, the accent for state and the main action
  only. Square everywhere: radius dimens at 0, Material's corner styles (search bar,
  pills, the main button) at 0, and `square.py` copies the drawables that write their
  radius in place with 0 (avatars stay round). JetBrains Mono (the desktop's terminal
  font, OFL) everywhere, including Material's type scale. Dark by default.
- **Words:** English only (Jami's translations name Jami); chats, requests, voice
  message, video message, send a file, "add by Jami username or ID"; copper where Jami
  named the app, Jami where it names the network.
- **Background:** the `noPush` flavor (no Google services) with "run in the background"
  on by default: a permanent notification keeps the daemon running, as the desktop
  stays in the tray (D-8).

## Building

Optionally on another Linux machine: `COPPER_BUILD_HOST=user@host scripts/remote-build.sh
android [prepare|daemon|apk]` copies the working tree and this machine's current Omarchy
theme there, runs `android/build.sh` (`nice`), and copies the APK back to
`~/builds/copper-android/`. On Ubuntu the tools come from apt (`openjdk-17-jdk-headless
nodejs npm swig yasm nasm gperf meson ninja-build autoconf automake libtool autopoint m4`),
not `hosttools` (Arch only); first build there: 15 minutes on 28 threads.

`android/build.sh` (`hosttools` | `prepare` | `apk`). Needs the Android SDK in
`~/Android/Sdk` (platform 37, build-tools 37.0.0, NDK 30.0.16248370, CMake 4.1.2:
what Jami's `app/build.gradle.kts` asks for), JDK 17, Rust with the
`aarch64-linux-android` target (Jami's `yffi`), node/npm (Jami's collaborative
editor). swig, yasm, nasm, gperf and meson come from Arch's packages unpacked under
`~/builds/copper-android/hosttools` when the system has none (no root). The first build
compiles libjami's contribs (about an hour); later ones take a minute or two.
Lessons: the client's submodule pin can lag the client (pin the daemon of the
client's date); the host's pkg-config files must stay out of the cross build
(`PKG_CONFIG_LIBDIR`); the SWIG bindings are generated before gradle.
`android/tools/emulator.sh` runs a headless x86_64 emulator (API 34, ARM translation)
for smoke tests.

## Verified (2026-11-27, emulator, 0.1.0.dev1)

Starts; the account wizard (dark, copper's words) creates an account without a username
or password; the chat list; a second local account adds the first by its Jami ID, the
request arrives under Requests, is accepted, messages go both ways (delivered and
read), the notification shows with the j and reply actions; the background service
runs; settings; installing over keeps the data. Not tried: calls, voice and video
messages, files (the emulator has no audio and no files to pick), linking with the
desktop, a real phone.

0.1.0.dev2 (2026-11-27, emulator): the list, the filters and a conversation in the new
look. The splash before the app starts still follows the system's light or dark.

0.1.0.dev3 (2026-11-28, emulator):

- **Themes at runtime** (`android/tools/themes.py`, `android/themes/`: Omarchy's
  `colors.toml` files, MIT). Every colour role of `brand.py` becomes an attribute
  `jc_<role>`; each theme a style `CopperPalette_<Name>` with brand.py's roles of that
  palette; `@color/<role>` in layouts, drawables, colour lists, menus and style items
  becomes `?attr/jc_<role>` (140 files); the app's root themes get `jc_<role> =
  @color/<role>`, so "as built" is unchanged; Kotlin's `ContextCompat.getColor(…,
  R.color.<role>)` and `<context>.getColor(R.color.<role>)` go through
  `CopperPalette.color` (13 files; a few call sites written differently keep the build's
  colour). `CopperPalette.kt` applies the chosen style in `onActivityPreCreated` (API 29+;
  older phones keep the build's palette), sets light or dark from the theme, and
  recreates the open activities on a change. Quiet text is checked for contrast
  (light themes give `dark_foreground` a near-background colour). The desktop sends
  `application/x-copper-theme+json` `{name, mode}` to its own account; `AccountService`
  hands it to `CopperPalette.fromDesktop`, which takes it only from our own account.
  Seen in the emulator: nord, white (light), and "same as my Omarchy desktop" switching
  to nord when a test desktop sent it. A chosen theme sets the day or night mode itself
  (Jami's switch would follow the system for "light"). Light themes: the settings
  page's title stays too pale, and file icons are faint (to fix).
- **Restore from GitHub** (A1, `CopperRestoreActivity.kt`, `tools/restore.py`): device
  flow with the app's client ID (a string resource from `crates/copper/github-app.json`),
  `index.json` and the account file through the API with the token in memory, Argon2id
  (BouncyCastle, already in the dependency cache) and ChaCha20-Poly1305 (the platform's
  cipher, API 28+) with the header line as associated data, exactly like
  `crates/copper-backup`; the archive goes to Jami's own import screen, which Copper skips
  (no archive password). Tested in the emulator with a debug-only entry that reads a
  pushed file: a wrong password says so, the crate's sample decrypts, and a fresh
  `copper backup --file` of a test account came back on the emulator with its
  conversation. The GitHub sign-in itself waits on "Enable Device Flow" in the app's
  settings.

0.1.0.dev4 (2026-12-01, emulator, proposal): the home screen in the compact panel's
look (`tools/look.py`, `overlay/…/CopperBar.kt`, the overlay's `item_smartlist.xml`). The
bar fills `frag_home.xml`'s new `copper_bar` and reaches under the gesture bar (the home
screen's own bottom padding); chats and contacts check Jami's (hidden) filter chips,
devices opens account settings, accounts the account picker (the search bar's avatar),
settings the app settings. The + opens Jami's new-chat search with flat buttons. New
roles in `brand.py`: `copper_bar`, `copper_panel`, `copper_bright`, `copper_raised`,
`copper_quiet`, `copper_hair`. Still Jami's: the conversation, account settings, round
avatars.

0.1.0.dev5 (2026-12-01, emulator, the discussion's answers): `CopperBar` takes the four
entries and your picture (`setAvatar`, fed where HomeFragment built the search bar's
avatar; the search bar leads with a search icon). `CopperRows` marks the last event and
shows quick chat and call on the contacts tab (`CallActivity` with `ACTION_CALL`).
`CopperFilesActivity` (Hilt) searches every conversation for
`application/data-transfer+json` and opens files through Jami's file provider.
`CopperTranscripts` hides a "📝 " reply's row (GONE, height 0, tagged to restore on
reuse) and adds its text under the voice message's bubble (the bubble's row moved into
an inner row); a transcript arriving later redraws its message; audio files up to
32 MB are fetched once by themselves. AvatarDrawable never crops a circle. Seen in the
emulator against test profile fa: voice messages fetched, transcripts folded, "online".

0.1.0.dev6 (2026-12-01, the desktop's 0.5.4.dev11): the new logo (white shapes on
transparent, the dot in verdigris; launcher, notification, themed and Jami's logo slots,
all from `scripts/icon.py`). Folder notices (`CopperNotices.kt`): a text starting with
"📁 added " gets Jami's contact-event row (`getMessageViewType`), a coloured line in the
middle; several files open into the list with a tap; the row is put back when reused for
a real event. The files screen as the desktop's: conversations with files, then a
conversation's Chat with a sort bar (name, owner, kind, size, sent; a tap again turns the
order round), the download icon on files not here (a tap downloads through
`AccountService.acceptFileTransfer`), and the folders the chat announced (they sync on
the computer). A folder icon in a conversation's bar opens its Chat.

0.1.0.dev7 (2026-12-01): restore from GitHub said the backup's repository was missing on
a real phone. The GitHub App's token sees only the repositories the app was given, and the
desktop pushes `copper-backup` with the user's own `gh` sign-in, so the app was never given
it. A 404 on `index.json` now shows **Give Copper the copper-backup repository** (the app's
installation page) and **try again**.

0.1.0.dev8 (2026-12-02): the phone stopped receiving overnight until the app was
restarted. copper has no push, so it receives while its background service runs; Jami's
`DaemonNetworkMonitor` turns the accounts off when the network looks gone, Doze blocks
the network of apps it has not exempted, and on leaving Doze the monitor looked again only
at once and 100 ms later. `tools/wake.py`: it looks again for a minute after Doze (1, 5,
15, 60 s) and when the network comes or is unblocked; the app asks once to be left out of
battery optimisation (`CopperWake.kt`). Notifications showed Jami's logo: its PNGs per
density won over copper's vector, so `build.sh` removes them. Video messages (`video_…`,
`video-…`) are squares, the picture filling them and centred, and play in the chat
(`CopperVideo.kt`): a tap on play plays it there, a tap while it plays opens Jami's full
screen viewer, at the end it is back on its first picture. The bar follows the desktop's
order: chats, contacts, files, settings.

0.1.0.dev9 (2026-12-03): the phone still showed Jami's logo for the app. The adaptive
launcher icon was copper's, but the APK kept Jami's launcher PNGs (`mipmap-*dpi/`), which
Android uses where it does not take the adaptive one; `scripts/icon.py` now writes copper's
(the logo on a black rounded square) into the overlay.

0.1.0.dev10 (2026-12-03): with dev8 and the battery exemption refused, the phone again
stopped receiving overnight, and opening the app did not help: Jami reconnects only when
Android reports a network change, and its refresh job runs every 12 hours.
`CopperWatch.kt` checks the accounts when the app opens, when the screen turns on, and
every minute while the phone is awake. An account that is off, or not registered for two
minutes, is turned on and the daemon reconnects (`connectivityChanged`); after three
minutes asleep or away it reconnects anyway (at most every 30 s, never in a call). While
Doze blocks the network it waits (the monitor brings the accounts back). It writes what it
did to `Android/data/io.github.zengardenlabs.copper/files/copper-watch.log` (last 500 lines).
Without push or the exemption, Android still gives no network in deep sleep: messages
arrive in Doze's maintenance windows and when the phone wakes.

0.1.0.dev11 (2026-12-03): cards as the desktop sends them (the feed's posts and stories,
@copper's drafts and recipe changes, cards people post in chats) are drawn like X posts
(`CopperCards.kt`, hooked by `tools/cards.py`): they take the event row's whole width with
the author's picture and name, the source's tag, the title, a 16:9 picture (▶ on videos),
the text cut after five lines with "more", the why line, a story's links and Wikipedia
terms, then 💬 👍 👎 and open. A reply to a card is a comment: its own row is hidden, 💬
opens the comments under the card, "Write a comment…" uses Jami's reply bar. Drafts have
create / try once / change it. The chat list and notifications show a card in words.
Not yet: posting a card from the phone, a Feed tab, day separators above card rows.

0.1.0.dev12 (2026-12-08, discussion 2026-12-08-timeline): `CopperFeedActivity.kt`, opened
from the bar's feed icon: it searches every conversation whose description starts with
"copper channel" or "copper live" (all messages, `searchConversation` without a query), keeps
the cards and the replies (comments), and shows the newest version of each story. Now
(day groups, channel chips, swipe with a touch listener: left not for me, right dive
in), Stories (groups by origin, archived toggle), Catch up (deck), a story's page (what
changed since read, timeline, comments, asks sent as "@copper …" replies to the newest
version, a field for comments). Not for me hides at once and sends 👎 when the undo bar
goes; later sends 👀; mark as outdated 🕰. Read times, hidden cards, seen cards and hidden
channels are preferences (`copper_feed`). Research and follow write "research: q" /
"follow: t" in the live chat and open it (the cost is answered there). `CopperCards.Card`
reads the new fields (date, undated, story, origin, entries, log, updated, archived);
chat cards show when, a story's origin and last entries, and mark as outdated. Corners:
`CopperPalette.radius()` is 0 unless the desktop's theme message says `corners: rounded`
(6 dp). Verified in the emulator: the screens open (no channels on its test account, so
cards were not drawn there). Not yet: archive, merge, delete and how often from the
phone (they go through @copper's chat).

0.1.0.dev13 (2026-12-08): dates on every card, in chats and in the Feed: news
"published <sources' day> · found <day time>", stories "updated <day time>"
(`CopperCards.stamp`).

0.1.0.dev14 (2026-12-13, discussion 2026-12-12-phone-shapes, the user's answers in the
mock-up): the first build under Copper's id (`io.github.zengardenlabs.copper`; dev13 was
still `io.github.dzanaga.joma`, so it installs beside it and the account moves by restore
or link). The look:
- **Theme** `android/themes/copper.toml`, the default (`COPPER_ANDROID_THEME` overrides):
  dark only for now; `role_<name> = "#hex"` lines override `brand.py`'s roles (accent and
  mine cupric dark, theirs violet dark, rim copper vivid, wire copper soft).
- **Font** Google Sans Flex (OFL, static instances: regular, medium, bold, bold slanted,
  made with fonttools' instancer), `@font/copper_sans`; the files screen keeps JetBrains Mono.
- **Shapes** (`CopperShape.kt`): Settings → appearance → **Shape**, slanted (default) or
  round. Slanted: parallelograms (12° buttons, avatars, chips; 6° bubbles and cards), torn
  at medium strength (the mock-up's mulberry32 tear) except cards; a black ink shadow;
  avatars with a rim (copper, verdigris for unread, cupric in a call, red blinking while
  one rings). Round has no tear.
- **Edge** (`CopperEdge.kt`): a wire along the screen's edge (the display's corner radius),
  copper at rest, a pulse for a message in or out, cupric during a call, red pulsing slowly
  while a voice message records (video messages: not yet).
- **Title** (`CopperTitle.kt`): "CHATS" in bold slanted capitals, speed lines, a tear; the
  **+** button over the list opens the search/new chat.
- **Icon**: the centre dot copper (`scripts/icon.py` `ANDROID_DOT`; the desktop keeps its own).
- **Quiet notifications** (`CopperQuiet.kt`): a card notifies only when it is a draft, or a
  story you follow (followed topic or question, or one you have opened) with a new entry
  (★ in its log), at most one story every three days; other cards (news, daily stories) are
  silent. A message from a person always notifies unless the chat is muted.
- **Mute** in a conversation's ⋮ menu (the swarm's `notification` preference, as Jami's
  conversation actions), a struck bell in the list.
- **Stories**: a story card opens its page (tap the card, its title or ▷ open story); the
  page loads the chat it came from, keeps a channel whose profile is slow to load (before,
  the story was "gone"), and lists its links as large rows (timeline entries, sources, look up).
- Build: the contribs' `.pc`/`.cmake` files named the old `joma-android` folder; they now
  point at `copper-android`. Hooks in `android/tools/copperlook.py`.

0.1.0.dev15 (2026-12-13, the user on the phone: "avatars half a centimetre, everything too
small"): the mock-up's sizes, scaled from its 282px-wide screen to the Pixel 9's 412dp
(×1.46). Chat rows on two lines (name and time, the last message under it), 60dp avatars,
17sp names, 15sp messages; the bar 64dp with 28dp icons (`FIT_CENTER`: the 24dp vectors
were never scaled up); in a conversation 40dp avatars beside messages, 16sp bubble text, a
46dp header avatar in the app's shape with its rim (`CopperShape.header`).

0.1.0.dev16 (2026-12-13, the user): a slanted avatar is as high as it is wide (a square
side s leaning by s·tan 12°, centred; its box is wider: 72×60dp in the list, 56×46dp in the
header; round avatars are circles on the shorter side); the bar 60dp with 25dp icons (28dp
was too big); story timelines newest first (the Feed's story page, its cards, chat cards).

## Decisions (to revisit after testing on the phone)

- A-1 Build on Jami Android's whole app and reskin it, rather than new screens on its
  service layer: everything (groups, voice and video messages, files, calls, link a
  device, notifications) works on day one; copper's own screens can replace Jami's one
  by one later.
- A-2 Overlay and patches on pinned upstream sources, not a fork in the repository:
  the repository stays small and a Jami update is a revision bump plus re-checking the
  patches.
- A-3 No push (no Firebase, no UnifiedPush): a background service instead; costs some
  battery. UnifiedPush is the next candidate if battery matters.
- A-4 Omarchy's themes built in, chosen at runtime, or following the desktop (user,
  2026-11-27, question 9); the build machine's theme is the default ("as built").
- A-5 English only, like the desktop.
- A-6 arm64-v8a only, debug-signed (the Android SDK's debug key, `~/.android`,
  outside the repo: an APK built on another machine cannot update this one).
- A-7 Jami Android's latest commit (2026-11-23) with the daemon of that day, not the
  last release: the client's code needs it, and Jami's releases are cut from master.

## Open questions

- Should copper's own screens (tab strip, tiles, compact rows) replace Jami's, and which first?
- Hide what Jami Android has and copper does not (feeds, SIP accounts, management
  server, donations), or keep it?
- Push (UnifiedPush through a distributor such as ntfy) or the background service?
- A release key and a channel (GitHub releases, F-Droid repository, Obtainium)?
