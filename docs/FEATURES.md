# Features

## Layout
A rail of five icons (on the left, or along the bottom in the compact panel): **chats**
(Ctrl+1), **feed** (Ctrl+2), **contacts** (Ctrl+3: the people you were last in touch with, and the calls
and shares running now), **files** (Ctrl+4) and **settings** (Ctrl+5). In settings, account, devices and agents have two columns: the list with adding and
removing, and the chosen one's details and actions (backup, GitHub, username; a device's
name, connection, revoke, sync; adding a device step by step). The open one is in the
accent. At its end: an update when there is one, the panel/window switch (back to the
panel: an arrow toward the corner), and your picture with a dot for your state (green
online, grey invisible, yellow connecting, red offline): a click opens your account in
settings (change avatar, rename, choose a username, become invisible, GitHub, backup).
What is chosen anywhere (a tab, a conversation, a contact, a section, a button that is on)
shows like the rail: the accent on a lighter fill.

Beside it the list (names in bold, the last message under them; requests, starred and
recent apart) and the conversation. Messages are boxes: yours on the right in blue, other
people's quiet, an agent's in the accent's tint; one that could not be sent has a red
line. Avatars and the one main button of a screen are slanted, everything else is square. The conversation's
header has call, video call and share; **⋯** holds star, quick messages, send a file and
remove from the list. Attach, emoji, YouTube, voice and video messages are inside the
message field. Notes that used to be in the status line pass at the bottom of the
window. **F1** (or Ctrl+/) lists every key.

The compact panel (under the bar, or any window narrower than 700 px) is the phone's
layout: one column, the list, then one conversation (back returns), and the tabs as a
bar along the bottom, hidden while a conversation or a folder fills the panel.

## Account
Creating an account asks for your name (what contacts see), then an optional username:
it is registered on Jami's name server once the account is online, so contacts can find
you by it. Without one, "choose a username" in your picture's menu registers it later. Copper
writes the profile contacts receive (accounts made by Copper 0.2 and earlier had none, so
contacts saw a 40-digit ID; it is added the next time the account comes online).

One machine can hold several accounts, each its own identity with its own contacts and
history. The **accounts** tab shows the open one, the others on this machine (a click
opens one), **create a new account** and **log in with another device** (brings an
account you already have; its username comes with it, nothing to choose) (`copper accounts`,
`copper account <name>`). Copper reopens the last one at start. The others stay connected,
but only the open one is shown and notifies. The bin next to your name removes the
account from this machine: two clicks when your other devices keep it, else typing
`delete`, since an account no other device has is lost for good.

## Settings
The sliders icon on the rail (Ctrl+5) opens a page in place of the list and the
conversation (the icon again, ✕ or Esc closes it), with sections on the left: **account**,
**devices**, **agents**, **appearance**, **audio**, **video**, **desktop share**, **keys**
(every key, as F1) and **about**. A chosen option is filled with the accent.

**Appearance**: the **theme** is the desktop's (Omarchy's, followed live), or one of
Copper's: Copper (graphite and copper, where a new install starts), Cupric (blue) and
Omarchy's themes, built in. **Import a theme file** takes any file with the keys of
Omarchy's `colors.toml`; it is kept in `~/.config/copper/themes/`. The **accent** is the
theme's or another colour. Whatever the theme, Copper lifts its colours until every text
can be read on every fill (contrast 4.5). The **font** is Copper's (Inter, titles in Space
Grotesk) or the terminal's; the **text size** small, normal or large. Phones set to "same
as my desktop" follow. From a script: `copper theme` (lists them), `copper theme
desktop|<name>`, `copper theme import <file>`, `copper accent <#rrggbb>|theme`, `copper
font copper|terminal`, `copper text-size small|normal|large`.

Audio and video: microphone, speakers and the device that rings;
noise and echo removal (auto, Jami's, the system's, off) and automatic gain; the camera,
its resolution and frame rate; call quality (auto lets Jami adapt; low, medium, high
fix the video bitrate at 0.5, 1.5 or 4 Mb/s, applied again at every start since the
daemon forgets it); the Copper desktop share's frame rate (30 or 60). Saved in Jami's own
configuration, and `share_fps`, `video_quality` in `quick.toml`.

## Your picture
Your picture at the bottom of the rail opens your account: **change avatar** (or a click on the
big picture there): choose a
picture (cropped square) or **draw**. Contacts receive it with your profile and see it in their
lists, headers and messages; `copper avatar <file>|--remove`. Pictures of contacts show wherever
they appear. On an account with several devices (computers, phones), the picture and name
you set last win on all of them; an older copy that comes back from another device is
replaced (since 0.6.0-dev.12 on every device running Copper).

**Draw:** a grid from 8×8 to 128×128 cells (the slider under it; the picture is scaled
along), pen, eraser, fill, line, box and circle (press and drag; a circle from its middle),
the pen's width from 1 to 8 cells (for the eraser, line, box and circle too), mirror,
colours from a grid of hues and greys (shift+click a colour: the background), **undo** and
**redo**, clear, a live preview. **save image** opens the save dialog (it starts in
Pictures/Copper) for the folder and the name of a PNG of about 1024 pixels; **use as avatar**
sets it. `copper drawing pen <1-8>`, `copper drawing save [file]` (without a file: the dialog).

**Turtle!** (beside draw): Logo's turtle with Scratch's blocks. Click a block to add it
where the orange ▸ line is: after the chosen line, inside a chosen repeat or if. **end
repeat** (or **end if**) in the palette, lit while the line is inside one, moves it after
that repeat or if, one level per click. The blocks: forward, back, left, right, go to,
home, pen down, pen up, colour (a hue, 0-360), repeat, if. Click a value to type it: a
number or an expression with `i` (the repeat's turn: 1, 2, 3…), `j` and `k` (the repeats
around it), `n` (the grid's size), `x`, `y`, `heading`, `+ - * / % ^`, `sin cos tan sqrt
abs round rnd`; an if takes `== != < > <= >=` with `and or not`. ↑ ↓ move the chosen
line, the bin removes it. **run** walks the turtle over the grid (slow, normal, fast or at
once; "clear first" starts from an empty grid), and a change to a value runs it again.
**examples**: square, circle, star, flower, square spiral, swirl, golden sunflower,
staircase, snowflake, rainbow rose. The program is kept per account.
`copper turtle --list`, `copper turtle <example>|<program.json> [--size N] [--out file.png]`
runs one without the window; `copper ui turtle:<example>` shows one running.

## Presence
Jami only knows whether a contact has a device on the network (phones with push and a
Jami app in the background always do), so Copper users tell each other more:
- a full green dot: active on Copper (input in the last 5 minutes);
- a faint dot: reachable on Jami, or away on Copper;
- the conversation header says "active now", "away since 14:20", or "on Jami · seen
  14:32" (the last time they were active on Copper, or wrote).

**become invisible / visible** in your picture's menu: invisible sends contacts nothing, and those who
saw you active forget it; you still see theirs. Jami's own reachability cannot be
hidden. Saved as `invisible` in `~/.config/copper/quick.toml`.

## Contacts
The **contacts** tab (Ctrl+3, or Ctrl+Shift+K) lists everyone you added, with or
without a chat:
- requests waiting for you on top (accept or decline);
- each contact with the presence dot, a star, and quick buttons: message, call, video
  call, share the desktop, send files ("waiting" until they accept your request);
- **star:** the contact goes to the top; **drag** contacts (the ⋮ handle, or the whole
  row) to put them in any order. Dropping one among the starred stars it, below them
  unstars it;
- **block** (click twice): Jami's ban. No messages, calls or requests from them, and no
  Copper presence to them; they are not told. The history stays. Blocked contacts are at
  the bottom with **unblock**; unblocking brings the old chat back (Jami also starts a
  new empty one, which Copper hides);
- **remove** (click twice): the contact and your chat with them leave Jami; add them
  again with + if needed.

Saved in `~/.config/copper/quick.toml` (`starred`, `contact_order`).

## Your devices
One Jami account can live on several devices (Copper or the Jami app); each has every
conversation. A message you send reaches your other devices first, and a contact who
was offline gets it from whichever of your devices is online, even if the one you wrote
on is off (tested: sender off, the second device delivered within seconds).
- **Devices** tab: your devices, "this device" first. A dot shows which ones run Copper
  now (active or away; they tell each other, also when you are invisible to contacts).
  The pencil renames this device; ⊘ revokes another (click twice): it loses the account.
- **Link a device:**
  1. on the new machine, Copper's welcome screen: **link to your account** shows a code and
     its QR (or `copper link` prints it);
  2. on a device that has the account: **Devices → paste the code** (the tab shows the
     steps and the commands to copy) (or `copper link-device <code>`; the Jami app scans the QR);
  3. Copper asks whether to send the account to the device at that address; the command
     line sends it without asking. An account with a password asks for it on the new
     device.

## Connection info
The signal button on a contact (Contacts) or on one of your devices (Devices) shows the
live connections to that contact's or device's devices: the state (connected, TLS
handshake, ICE negotiation, connecting, waiting), the address, the path, and the
channels open on it (messages, conversation sync, file transfers, tunnels). The path is
**relayed** (through the account's TURN server, turn.jami.net by default: shown in yellow,
slow), **Tailscale** (or Tailscale through a DERP relay, also yellow), **local network** or
**direct**. Devices connect when there is something to send, so "not connected now" is
normal. `copper connections [<to>] [--json]` prints the same for every connection, or for one
conversation's members.

## Folder sync
The **files** view (the folder icon in the rail, Ctrl+7) holds every synced folder. Turn
sync on there, **add folder**, and it is kept the same on all your devices that run Copper
with sync on (Copper runs its own Syncthing, reached through Jami: no server, no account).
Folders from your other devices appear in `~/copper-sync/`. Devices keeps one line and a
link here. Needs `syncthing` installed.
- **With people.** **share…** on one of your folders offers it to a contact or to a
  conversation's members. They see the offer in the conversation and in files (join /
  not now); joined, it syncs into `~/copper-sync/<name>`. The owner writes, members read;
  the owner (or an admin) switches a member to **writes**, or **everybody** at once; the
  owner names **admins** (group chats that become working groups). A member who only reads keeps
  what they change or delete on their side (the file stays in the folder for the
  others); **undo my changes** brings the shared files back.
- **A conversation's files.** With sync on, a file you send in a conversation is also
  copied into the conversation's folder, `~/copper-sync/conversations/<conversation>/<you>/`,
  sorted into `images`, `gifs`, `audio` (voice messages in `audio/messages`), `video`
  (`video/messages`) and `documents`. Each member's files are their own folder: they
  write it, the others read it. The first file offers the folder to the members; once
  you join one member's files (or share your own), the others' join by themselves.
- **In the conversation.** The folder in a conversation's header (or on a contact in
  Contacts) shows its files in place of the messages; the files tab shows the same view on
  the right when a conversation is chosen in its left column. At the top, **Chat** (every
  file sent in the chat, voice and video messages included, also with sync off, and those
  in the members' synced folders, once each) and the folders added next to it. Chat is one
  list with name, owner, kind, size and when it was sent, newest first; a click on a
  column header sorts by it, again turns the order round. A file not on this device shows
  the download icon and downloads with a click. A click selects (open, show in folder,
  copy path), a double click opens. **new folder** next to Chat makes a folder shared with
  the members (sync on) and asks who edits it: **Only I edit** (the default: the others
  read), **Everyone edits** (each edits their own is not built yet), then **create** (or
  Enter; **cancel** or Esc); the members see it
  with **join** / **not now**, and once they joined a conversation's files, new folders
  join by themselves. Inside a folder, **new folder** makes a sub-folder (if you edit it).
  **open in file browser** opens where you are in the system's file manager. Files
  dropped at the top or on Chat are sent in the chat; dropped on a folder you edit, they
  are copied into it. What Copper adds to a folder (a new folder, dropped files) is told in
  the chat as one coloured line, “Mara added folder Trip plans”, “Mara added Trip
  plans/plan.pdf”, or “added 3 files to Trip plans ▸”, which a click opens into the list;
  a click on a file opens the folder with it chosen. It is a text message starting with
  📁, so the Jami app shows it as text. The folder again, or **messages**, goes back. `copper files chat <to>
  [kind] [--json]`, `copper files folder <to> <name> [owner|everyone]`, `copper files put <to>
  <folder[/sub]> <file…>`, `copper files add <to>
  <file>`, `copper ui chat-files`.
- **The folder view** shows the members (who reads, who writes), each device that syncs
  it with the path to it (relayed in yellow: slow for large files), your devices with a
  switch each, and the files: a folder opens, a click selects, a double click opens
  (pictures in Copper's viewer), **show in folder**, **copy path**, **open in file
  manager**; keys: j/k or the arrows move, Enter opens (a folder: goes in), Space shows a
  picture, Backspace goes up, Delete deletes (asking first); dropping files copies them in; the bin on a selected file moves it to the
  trash after a second click (it goes from the other devices too, which the second click
  says). When two devices changed a file at once, its row says **conflict** with **keep
  this** and **keep the other** (Syncthing's `.sync-conflict-` copy is folded under it).
  Old versions of changed and deleted files stay 30 days in the folder's `.stversions`.
- Commands: `copper sync on|off|status [--json]`, `copper sync add <path> [label]`, `copper
  sync remove <folder>`, `copper sync share <folder|path> <contact|conversation>`, `copper sync
  offers`, `copper sync join <folder> [path]`, `copper sync decline|leave <folder>`, `copper
  sync write <folder> <contact|all> on|off`, `copper sync admin <folder> <contact> on|off`, `copper sync device <folder> <device> on|off`,
  `copper files [--json]`, `copper files ls <folder> [path] [--json]`, `copper files show
  <folder>`, `copper files open <file>`. Contacts: `copper add <id>`, `copper requests`, `copper
  accept|decline <name|id>`.

## Backups
`copper backup` encrypts the open account (or `copper backup <name>…`, `--all`) with one
password and puts it in your private repo `github.com/<you>/copper-backup`, through your
`gh` login (Copper creates the repo, private, and refuses a public one). `--file <path>`
writes the backup to a file or a folder instead. `copper restore [<name>…] [--file <path>]`
brings accounts back, with the same Jami id (contacts and username stay valid); the
conversation history comes back from your contacts and other devices. Copper asks for the
password in its window (twice for a backup), never on the command line: a forgotten
password makes the backup useless. `copper backup list`, `copper github status`.
- **On a fresh install** (or Accounts → new account): **restore from your backup** on
  the welcome screen lists the accounts in your backup repo; pick them, type the
  password once, and the account opens. `copper restore` works there too.
- **Synced folders come back too**: a backup also keeps, encrypted beside the account
  (`<id>.sync.copperbk`), whether sync was on, the folders and the folders shared with
  contacts. After a restore, files shows **From your backup · set them up again** (or
  `copper sync restored [yes|no]`): the folders return at their places (moved under the new
  home folder if it differs) and fill from your other devices and contacts.
- **An account that still runs elsewhere** gets this machine as a new device. Your other
  devices then show "new device … joined your account" in Devices with **keep** and
  **revoke** (also for a device linked from another of your devices), until you choose.
  `copper devices [--json]` lists them, `copper devices keep <name|id>` keeps one.
- **Without gh**: Copper signs in with its own GitHub App (Copper Messenger). It shows a code
  (copy it, open github.com/login/device, type it); the app may write only your badge
  gist and the repo `copper-backup`. Copper keeps the token in memory until it quits. The
  app cannot create the repo: Copper says where to create it (private) and where to give
  the app that repo. `copper github signin` shows the code in the window.
- **Back up now** in Accounts asks the password each time (twice) and backs up every
  account on this machine; the line says when the last backup worked.
- **Automatic backups** (off unless you turn them on, Accounts → automatic): Copper asks
  the password once and keeps it, with the GitHub App's refresh token when there is no
  gh, in the system keyring (libsecret); then it backs up all accounts once a day.
  Turning it off deletes both from the keyring. `copper backup auto [on|off] [--json]`.

## The ✓ GitHub badge
- **Show yours:** Accounts → **link to GitHub** lists the open account in a public
  gist `copper.json` on your GitHub (through your `gh` login) and puts your GitHub name in
  the profile your contacts receive. Only the accounts you switch on are listed: one can
  be backed up and stay private. **unlink** takes it off again (the gist goes when it
  lists nothing). `copper github publish [label]`, `copper github unpublish`.
- **See theirs:** a contact whose profile names a GitHub user, and whose gist lists that
  Jami account, shows **✓ github.com/<name>** in the conversation's header. Checked when
  the profile arrives and again every 3 days, without a GitHub login.
- **Add by GitHub name:** type `gh:<name>` in the add field: Copper shows the accounts that
  user lists and adds the one you pick. `copper github find <name> [--json]`, `copper github
  add <name> [label]`.
- **When they move:** someone added by GitHub name stays tied to that name. If their gist
  later lists another Jami account (a lost or new one), their conversation offers to add
  it.

## Removing chats
The bin in a conversation's header takes it off the lists (window, bar, notifications);
it stays in Jami, and its messages keep arriving quietly. The bin next to + in the chats
list shows the removed ones: **restore** puts one back, **delete history** (click twice)
deletes the conversation on your devices only. The contact stays: Jami starts a new
empty chat with them. The removed list is `removed` in `~/.config/copper/quick.toml`.

## Messages
Requests on top (accept with Ctrl+Enter), then starred chats (the star in the header,
Ctrl+Shift+F) in the order you drag them to, then the others newest first. Add a contact by
Jami username or ID (Ctrl+N). History, typing indicator, unread counts, desktop
notifications when the window is not active: the sender's picture with Copper's logo in a
corner (their colour when they have none); @copper's messages with Copper's logo; a channel's
new posts do not notify (the Feed tab counts them). Names come from peers' profiles and the
name server.

Ticks after the time of your messages, as in WhatsApp: ✓ sent from here, ✓✓ on the others'
devices, ✓✓ in the accent colour once read (in a group, when everyone has); `!` in red if it
failed. Reading is what Jami calls "displayed": Copper sends it when you open the chat, when a
message comes into the open chat, and when you come back to the window with it open. The
Jami apps show the same states. `copper chat <who>` gives them as `ticks`.

## Replies, reactions, edits
Click a message (right click a file or picture) for what can be done with it:
- **reply**: the message field shows what you answer (✕ or Esc stops); your message
  carries a quote of it;
- **👍 ❤️ 😂 😮 😢 🙏**: a reaction, shown under the message with a count; a click on
  yours takes it back;
- **edit** (your own): the text returns to the message field; Enter replaces it, and
  the message says "edited";
- **delete** (your own, click twice): gone for everyone; its place says "message
  deleted".

These are Jami's own, so the Jami app shows them too.

## Voice and video messages, emoji, YouTube
Beside the message box:
- ☺ **emoji**: a grid; a click types one at the cursor.
- ▶ **YouTube**: searches YouTube for what is typed (yt-dlp, no account), a click puts
  the link in the box. A YouTube link in a conversation shows its thumbnail, title and
  channel (fetched once from YouTube and kept in `~/.cache/copper/youtube`); a click opens
  it in the browser.
- **GIFs** (the picture icon): the GIFs you keep in `~/Pictures/gifs` (`gif_dir` in
  `quick.toml` names another folder); typing in the message field filters them by
  name, a click sends one as a file, so it plays in the Jami app too. No online search:
  that needs an account and a key with Giphy or Tenor.
- 🎤 **voice message** and 🎥 **video message** (from the camera): record, then send
  or ✕. They go as files (`.ogg`, `.webm`) and play inside Copper:
  - a **voice message** looks like the Jami app's: a round play/pause button, the bars
    of its sound (they fill as it plays; a click on one jumps there), its length, and
    its words under it;
  - a **video message** shows a still picture and its length, and plays in the bubble
    (a click pauses), with its words as **subtitles** in time with the speech. The
    corner button makes it fill the window (Telegram's): bigger subtitles, a bar to
    jump with; Esc or the corner button goes back. Phone videos are turned upright.

## Transcribing voice and video messages
Voice and video messages (`.ogg`, `.m4a` from Jami for Android, …) in the open conversation come
by themselves, also ones sent before this device joined, and have **play** even before
they are here (it fetches, then plays). New ones (arrived since Copper started) are
**transcribed by themselves** (a video's sound too), one at a time: the words appear
under them (a long transcript is folded to a line: click for all of it) and stay in
Copper's cache (`~/.cache/copper/transcripts`). Older ones are not: **cc** under a voice
message, or on a video's corner, transcribes it now. A video's subtitles show only with
**cc** on. `copper transcribe <to> [n]` does the newest (or nth newest) one.
- **Your voice messages carry their transcript** (Settings → audio → my voice messages,
  on by default): once made, it is sent as a reply to the message that starts with 📝.
  Any Jami app shows it as a reply; Copper shows it under the voice message instead.
- **This device** (Settings → audio): transcribes **for itself** (default), **for all
  my devices** (an always-on machine: every conversation's new voice and video
  messages, also without opening them; the words reach your other devices that are on,
  and your own voice messages get their transcript attached even when sent from the
  phone), or **does not transcribe**. The page lists your devices that run Copper and what
  each does (they tell each other every half hour); while one of them transcribes for
  all, the others give it three minutes before doing a new message themselves. `copper
  transcription [self|all|off|send|nosend] [--json]`.
- **Settings → audio → voice messages**: Superwhisper is the engine (whisper.cpp was
  removed, user 2026-11-28): **superwhisper offline** (default: used only when
  Superwhisper is set to work offline, so voice messages stay here), **superwhisper,
  any mode** (in a cloud mode the voice message leaves this machine), or **off**.

## Watching together
Type `@youtube epic fails` (the YouTube button beside the message box writes `@youtube `
for you) and Enter: Copper searches and sends the first five results to the conversation
(as text with links, readable in any Jami app); Copper shows them as cards. Each has **for
me** (plays in your own mpv) and **together** (invites the conversation); when a session
runs, **queue** and **switch** instead. A single YouTube link's card has the same.

In a session everyone who joined plays the video in their own mpv, kept in step (a
seek aims ahead by how long that player takes to buffer; small gaps are closed by
playing up to 10 % faster or slower). The panel above the conversation shows the video,
the time, who watches and the queue, with **play/pause**, **next**, **end** and
**leave**. Every playback action (play, pause, seek, switch, next, end) is a proposal
that passes when at least half of the participants agree, the proposer included: two
people both command at once; in a group the others see it with **yes**/**no** and the
count. Doing it in mpv counts as proposing it (in a group your player stays with the
others until it passes). Adding to the queue needs no vote; at a video's end the queue
goes on. `copper watch-together <to> <url>` starts one from the command line.

## Feed and @copper
A second tab, under Chats (Ctrl+2): channels run by **@copper**, an agent on this computer.
Set it up once (the Feed tab or Settings › @copper): it gets a Jami account of its own (no
username; others see it as "copper · <your name>"). Channels are made in the Feed tab: **new
channel**, a channel's **change**, or **@copper** in the header open its chat in the right
panel. Tell it what to follow: it answers with a draft (what it looks for, what it skips, the sources,
the times) and three buttons: **create**, **change it**, **try once, don't post**.

A channel looks through Hacker News, Reddit, YouTube channels, blogs (RSS), GitHub
releases and web searches at its times, keeps what fits and posts cards: the source as a
coloured tag, a picture, the title, a short summary and **why** it is for you; a story card
brings several sources together, with Wikipedia links for terms. 👍 and 👎 teach it
(after a few, it adds "learned" lines to its recipe); **comment** opens the thread on the
right; write **@copper** there to ask why, to find more, or to say what to show less of:
recipe changes show as a line with **undo**. **send to…** puts a card in a chat.

**copper**, pinned on top of Chats, is @copper's live chat: ask about anything and it answers
with its sources, or with a story card (links, Wikipedia terms) when there is one. Comment
on a card there (its or yours) and it answers in the card's comments. `copper feed ask
[--in <card>]` does the same from the command line.

**Cards in any chat**: the card button beside the attachment one writes a card (title, a
link or several, which make a story, and text; the picture comes from the link). It is
posted like @copper's cards: everyone in the chat reacts (👍 👎) and comments, and its
comments open on the right of the chat, so a card works as a thread (comments do not fill
the chat). `copper card <to> --title … --link … --text …`.

The Feed tab lists All channels, yours (a switch turns one off: it stops running) and
those you follow. A channel's page shows its posts and its recipe (**recipe** shows or hides it); the
header's **edit** opens the chat with @copper about it, the recipe's **edit** a form: name,
what it is about, what it looks for and skips, sources (pick the kind, type the target),
the times, posts a run, old posts, who may call @copper, the models; **save** keeps it.
**invite** lets a contact follow it. The panel's buttons:
new channel, run all, usage, the model. Settings › @copper: the model
for each role (scout, writer, chat: haiku, sonnet, opus) and the usage per channel and
model. @copper thinks with Claude Code, installed and signed in here: runs count against that
account. `copper feed` drives all of it.

**Dates, news and stories** (discussion 2026-12-08-timeline). Every source keeps the date
it was published; when a feed or a web search gives none, @copper reads it from the page. A
card says when it happened and when its sources came out ("Dec 7 · 3 sources, Dec 5–7")
and when it was posted. Items older than the channel's window (**news is at most N days
old**, a week by default) are never posted as news: they go to the channel's archive and
into stories. A card whose sources have no date at all says **no date found** with **mark
as outdated** (🕰): `copper feed undated` counts how many come and how many were old, before
deciding to drop them.

There are two sizes. **News**: one thing, or a few sources telling the same thing.
**Stories**: an event with a dated timeline that grows. A run gives @copper the open
stories: what fits one becomes an entry of it, placed at its own date, and the story comes
back to the top as updated instead of a second card. An entry dated before what the story
already told is a late find, ◷ in blue for good; new entries are ★ in amber until you read
them; corrections ✎. Each update says what it changed, and a story opens with what changed
since you read it. Stories also come from **ask for research** (a question; the research
model, opus by default, with its cost said first) and **follow a topic** (a story @copper
looks at again every week or month), from every channel's runs, and from a channel's week
(its **digest**: week, month or off). Stories can be archived (they stop updating),
deleted, or merged; @copper suggests a merge when two look alike, never on its own.

The Feed tab has **now** (the timeline, newest first, a separator per day) and
**stories** (followed topics and research, stories, weeks). On each card **not for me**
puts it away (👎, which teaches the channel; **undo** above the list) and **dive in** opens
a story on the right, or a news card's comments. **catch up** shows one card at a time:
← not for me, → dive in, ↓ later. A story on the right: what changed, its summary, the
timeline with each source's date, who follows it, how often @copper looks again, **look
now**, archive, merge into…, delete, then its room: comments on any of its versions, and
**expand**, **what came before?**, **other side**, **correct this**, which ask @copper; what it
adds or corrects goes into the timeline. In @copper's chat: `research <question>`, `follow
<topic>` (then `go`), `stories`, `archive|unarchive <story>`, `merge <a> into <b>`, `delete
story <s>`, `undated`. `copper feed stories|story|research|follow|merge|every|not-for-me|
outdated|undo|undated|deck`, `copper feed archive|unarchive|delete|refresh story <s>`, `copper
ui feed-now|feed-stories|feed-catchup|feed-channel:<name>|feed-recipe|story:<id>`.

A channel's recipe opens only from **edit channel** in its header (picking a channel or a
chip shows its posts); the recipe has **edit** (the form), **@copper** (change it by
talking) and **hide**. Every panel on the right has **hide**, and the window's ✕ above a
panel closes that panel, not the window. Every card says its dates: news **published**
(its sources) and **found** (when @copper posted it), stories **updated** (the last update),
with the day always written, here and on the phone.

## Files
Paste a picture (Ctrl+V), paste files copied in the file manager, or drop files on the
conversation: they wait above the composer (✕ removes one) and Enter sends them, after
the text if any. Pictures (png, jpg, gif, webp, bmp) show in the conversation once here;
a click shows one large inside Copper, with before / after through the conversation's
pictures, **open outside** (the system's viewer) and Esc to close. Pasted pictures are kept in `~/.cache/copper/pasted` (Jami sends files
from where they are).
Send with the clip button in a conversation or `copper send-file`. Received files up to 50 MB download by
themselves into `~/Downloads/copper/` (a desktop notification says when); larger ones show
their size in the chat: click to download. Click a received file to open it. Files you
send from your phone or another computer come by themselves too, or with a click when
larger (they could not be downloaded at all before).

## In the bar
Copper lives in the system tray, which the Omarchy bar shows: the j in the theme's
colour, its dot verdigris online, copper with unread messages, red offline, grey invisible.
- **Click the icon, or Super+Alt+M (`copper toggle`):** the compact panel drops down under
  the bar at the right: the list, then one conversation at a time (Esc goes back).
  Again: it hides.
- **Right click:** open, invisible, start at login, quit.
- **Opening Copper** (the launcher, `copper`): a floating window, 980×680, centred, like a
  messenger app. the **expand** icon in the panel's rail pops out to it; the **tray** icon pops
  back in.
- **Closing the window** (the **✕** at its top right, red under the mouse, or Super+W)
  hides it to the tray; Copper keeps receiving messages and
  calls. `copper`, the launcher, `copper open` or an incoming call bring it back. Ctrl+Q,
  `copper quit` or Quit in the tray's menu quits. **Settings → about → window ✕**: "quits
  Copper" makes the ✕ (and Super+W) quit instead. `copper close` does what the ✕ does,
  `copper close-quits on|off` sets it.
- **`copper --hidden`** starts in the tray, as the login start does.

## Setting up
At every start Copper writes its launcher entry and icons (`~/.local/share/applications`,
`~/.local/share/icons`). A banner offers the rest, each with one click, and goes away
when done or closed:
- **pin the icon in the bar:** new tray icons wait in the tray's drawer; this adds
  `copper` to the tray's `pinned` in `~/.config/omarchy/shell.json`;
- **Super+Alt+M:** a block in `~/.config/hypr/bindings.lua`, offered only when the keys
  are free;
- **start at login:** the systemd user unit `copper.service` (`copper --hidden`); also in
  the tray's menu.

Each piece names the `copper` that wrote it (the mise shim when installed with mise), and
is rewritten at start if Copper moved. Backups: `shell.json.copper-backup`,
`bindings.lua.copper-backup`.

## Beside the Jami app
Copper and the Jami app share accounts and history, and only one may run at a time. When
the Jami app opens while Copper runs, Copper pauses (a notification says so) and comes back
by itself when the Jami app quits.

## Calls
Audio or video calls (Ctrl+Shift+C / V). A call coming in is asked about over the whole
window: **answer** (Ctrl+Shift+A), **with video**, **decline**. In a call: mute, camera,
share and hang up (Ctrl+Shift+E) are one bar, in the call's line or floating over the
picture when there is one. Remote video in the call panel; Ctrl+Shift+Enter gives it the whole
window, F11 the whole screen (as for a shared desktop, below).

## Desktop share
Without a call: the screen button in a conversation's header or `copper share <to>`. The other Copper asks its user ("… wants to show you their
screen": watch or decline, or `copper watch <to>`); no call starts and nothing goes into
the history. Either side stops it; the sharer's share ends when the viewer leaves. If the
peer has no Copper, Copper calls them with the microphone off and shares through Jami.
In a call: Ctrl+Shift+S. With a Copper peer: gliff's pipeline, sharp text, the pointer
drawn on the viewer. Otherwise: Jami's screen share through the portal.

**What to share.** With a Copper peer, Copper first shows every screen and window with a
thumbnail; pick one, or **area…** to draw a rectangle on a screen. A window is sent
alone, even when other windows cover it or it is on another workspace. In a call, "Jami's share" goes through the portal instead.
`copper share <to> --source screen:<output>|window:<address>|area:<output>@x,y,wxh|focused`
skips the question
(addresses as `hyprctl clients` prints them).

**What you share.** While sharing, a strip under the call (or the share's panel) shows
what goes out, as a live picture refreshed about once a second, with its name; "change"
picks another screen or window without interrupting the viewer.

**Pointing and drawing.** While watching a Copper share, the bar under it has **laser**
(your pointer shows on their screen as a red dot) and **pen** (drag to draw, four
colours); **clear** wipes the drawing on both sides. The sharer sees it on their own
screen, over every window and without catching clicks, and has **clear drawings** in
their share strip; drawings go when the viewer leaves or the source changes.

**The sharer draws too.** The share strip has **laser** and **pen** (four colours):
with one on, your pointer draws on the shared screen instead of clicking, and viewers
see it; a right click on that screen gives the pointer back. **screenshot** (in the
strip, and under the stage for viewers) saves the shared screen with the drawings in
`~/Pictures/copper` and sends it to the conversation. `copper draw laser|pen|off|clear|shot`
does the same from a key binding.

**Watching.** The bar under the stage drags to share the height between the stage and
the chat (double click: the stage takes the window, the contact list steps aside too).
The shared screen fills the stage, fitted; below it: **fit** (all of it),
**fill** (fills the stage, the rest by panning: for an ultrawide, the full height),
**1:1** (one pixel per screen pixel, the sharpest), zoom out/in, **follow** (when zoomed,
the view follows the sharer's pointer) and **full screen**. The mouse wheel or Ctrl with
the touchpad zooms where the pointer is; the touchpad, Shift+wheel or dragging pans
(and stops following); a double click, F11 or the button fills the screen, Esc comes
back. Ctrl+= / Ctrl+- / Ctrl+0 zoom in, out and back to fit.

## Quick Messages
Ctrl+. and Alt+1…9 in the window or the panel; `copper send` and `copper send-quick`.

## Command line
`copper chat <to> [n]` (JSON), `copper call <to> [--video]`, `copper share <to> [--source …]`, `copper watch <to>`,
`copper send-file <to> [path]`, `copper open <to>`, `copper block <to>`, `copper unblock <to>`, `copper link`, `copper link-device <code>`, `copper accounts`, `copper account <name>`, `copper devices [keep <dev>]`, `copper ui settings|profile|keys|menu|chat-menu|emoji|quick|close`, `copper connections [<to>] [--json]`, `copper sync status|on|off|add|remove`, `copper backup [list]`, `copper restore`, `copper github status|publish|unpublish|find|add`, `copper quit`, `copper probe [--bench]` (the
GPUs the desktop share can use).

## Install
`curl -LsSf https://raw.githubusercontent.com/zengarden-labs/copper-messenger/main/install.sh | sh`
installs `jami-daemon`, `syncthing` and `mise` with pacman, then the latest release with mise
(`COPPER_VERSION=<v>` picks one). By hand: `mise use -g github:zengarden-labs/copper-messenger@<v>` (needs the `jami-daemon`
package). Copper points its launcher and login unit at mise's shim, so a new version is
what starts next. `scripts/install.sh [host]` builds a release and installs
`~/.local/bin/copper` instead (for development or another machine over SSH); it refuses
when mise has Copper here, since the two would compete and the launcher would start
whichever ran last.

## Updates
Copper asks GitHub for its releases shortly after it starts and every six hours. When a
newer one exists, an orange download icon shows in the rail (and a desktop notification
says so once): it opens **settings → about**, where **update and restart** installs it
with mise and starts the new version. A Copper not installed with mise shows the command
instead. **Channel**: stable releases only (the default), or pre-releases too
(`prereleases` in `quick.toml`). Versions between stable releases are numbered
`0.5.2.dev0`, `.dev1`, … (`0.5.2-dev.1` for Cargo and in the release tag); publish one
with `scripts/release.sh "notes" --pre`.

## On macOS (first build)
Copper runs on macOS (Apple silicon, macOS 14.4 or later), built from source (D-37,
`docs/design/13-platforms.md`): the same app as on Omarchy, with its own libjami
(`macos/build.sh`, the phones' version and patches). **Copper.app** in /Applications
(`macos/bundle.sh`: Launchpad, Spotlight and the Dock start it; the `copper` command is a link
to the app's own program, so both reach the same Copper). What differs:
- its files are in `~/Library/Application Support/copper` and Jami's in
  `~/Library/Application Support/jami` (shared with the Jami app for Mac: one at a time, as
  on Linux); the socket for `copper …` commands is in `$TMPDIR`;
- the tray icon is in the menu bar (a click opens or hides Copper; the menu has the rest);
  closing the window hides Copper as ⌘H does, and the menu bar icon or the Dock brings it back;
- **Start at login** writes a LaunchAgent (`~/Library/LaunchAgents/io.github.zengardenlabs.copper.plist`);
  the bar pin and the Super+Alt+M shortcut are Omarchy's and not offered;
- notifications come through `osascript`, without the person's picture;
- the backup password and GitHub token go to the login Keychain;
- away after a while without input, from the system's idle time;
- desktop share: watching a Copper user's screen works (decoded on the CPU); sharing this
  Mac's screen, and Jami's own screen share, are not available yet.

Since 2026-12-31 the user's own Copper runs on a Mac (an account linked from another
device, @copper set up). Not yet tried on macOS: calls.

## On the phone (Android, first build)
Cards (the feed's posts and stories, @copper's drafts, cards posted in chats) show like X
posts: the author, the source, a picture, the text, 💬 👍 👎; 💬 opens the comments under
the card and "Write a comment…" answers it (0.1.0.dev11).

**Feed** (the second icon in the bar, 0.1.0.dev12): @copper's channels and live chat as on
the desktop. **now** lists news and stories by day, channel chips on top (tap shows one,
long press hides one); swipe a card left for not for me (👎 after a few seconds, **undo**
in the bar below), right to dive in. **stories** groups followed topics and research,
stories and weeks, with **+ ask for research** and **+ follow a topic** (they write to
@copper's live chat, which says the cost first: answer "go" there) and the archived ones.
**catch up** shows one card at a time (not for me, later, dive in). A story shows what is
new since you read it, the timeline (★ new, ◷ found late, ✎ corrected) with its sources'
dates, the comments of all its versions and expand / what came before? / other side /
correct this, which ask @copper. A card says when it happened; "no date found · mark as
outdated" marks an undated one. Cards and buttons are square, rounded when the desktop's
**corners** setting says so.

**The Copper look** (0.1.0.dev14): the name Copper everywhere and a copper dot in the icon;
the dark Copper theme (cupric accent, violet bubbles for others, copper rims) in Google Sans;
slanted, torn buttons, avatars, chips and bubbles with an ink shadow, or **round** ones
(Settings → appearance → **Shape**); a copper wire along the screen's edge that pulses for
messages, turns blue in a call and red while recording a voice message; avatars ringed
green for unread, blue in a call, red blinking while a call rings; the title "CHATS" and a
**+** button over the list. **Mute** a chat (people, groups or @copper's channels) from its
⋮ menu; a struck bell marks it in the list. @copper's cards stay quiet: only a draft, or a
new entry in a story you follow, notifies, and at most one story every three days. Tap a
story card to open the story; its sources and links open in the browser. It installs beside
the older Joma build (a new id): restore or link the account, then remove Joma. Sizes as in
the mock-up (0.1.0.dev15): chats on two lines with large avatars, larger text in bubbles,
a larger bar. A story's timeline lists the latest entry first (0.1.0.dev16).

`android/build.sh` builds **copper for Android**: an APK (arm64) at
`~/builds/copper-android/copper-<version>.apk` (for example `copper-0.1.0.dev2.apk`), installed by hand (open it on the phone and allow
installing from that app; Play Protect warns about an unknown developer). It is the
Jami Android app with copper's name, icon, palette, font, icons and words, and its own id
(`io.github.zengardenlabs.copper`), so it installs beside the Jami app. What Jami Android does,
it does: an account created on the phone or linked from the desktop (desktop: Devices →
paste the code the phone shows), chats with people and groups, requests, adding by
Jami username or ID, voice and video messages, files and pictures, notifications, calls.
Square and flat like the desktop, in the colours of the desktop's Omarchy theme, dark by default; it stays running in the background (a permanent notification) since it
has no Google push. copper's own extras (desktop share, presence, watching together) are
not there yet. Verified in an emulator (account, a chat between two local accounts,
notifications); calls, voice messages and files not yet tried. Design:
`docs/design/07-android.md`.
- **Themes** (0.1.0.dev3): Settings → appearance → **Theme** lists Omarchy's 23 themes
  (catppuccin, nord, tokyo-night, the light ones…), **As built** (the build machine's
  theme), and **Same as my Omarchy desktop**: your desktop Copper tells your devices its
  theme (at start, when you change it, and every half hour), and the phone follows. Light
  themes switch the app to light. The dark-mode switch is gone: the theme decides.
- **Restore from your GitHub backup** (0.1.0.dev3, first screen of a new install, under
  import from backup): sign in with Copper's GitHub App (a code to type on GitHub), pick
  an account from your private `copper-backup`, type the backup's password; the account
  comes back with the same Jami ID, contacts and username (the phone joins it as a new
  device; your desktop shows it under new devices).
- **The compact panel's look** (0.1.0.dev4, 0.1.0.dev5): a bar at the bottom like the
  desktop's: chats, files, contacts, settings, and your picture (the account picker).
  One-line conversation rows with square avatars, the desktop's times and a mark for the
  last event; **+** in the search bar starts a chat. Contacts shows quick chat and call.
  **Files** lists every file sent in your conversations (it opens with the phone's apps,
  or its conversation when not downloaded). Settings starts with **Account** and
  **Devices**. In a conversation: a voice message's transcript sits under it (long ones
  cut, "more" shows the rest), voice messages download by themselves, 24-hour times,
  online / reachable / offline under the name, the send arrow instead of 👍.

## On the iPhone (started)
`ios/` builds **copper for iOS** on Linux, without a Mac: `ios/build.sh` (or
`scripts/remote-build.sh ios` on another machine) builds libjami for the iPhone, then
`xtool dev` in `ios/app` builds the app, signs it with your Apple ID and installs it over
USB. It is Copper's own SwiftUI app (not Jami iOS reskinned), id `io.github.zengardenlabs.copper`.
- **Restore from your GitHub backup** (the first screen while there is no account): sign
  in with Copper's GitHub App (a code to type on GitHub), pick an account in your private
  `copper-backup`, type the backup's password; it is decrypted on the phone and the iPhone
  joins the account as a new device (your desktop shows it under new devices).
- **Chats:** one line per conversation, newest first (name, last message, 24-hour time),
  your account's state at the top; a conversation shows its text messages (yours on the
  right), calls, files and members as quiet lines; send text. Names come from the
  contacts' profiles and Jami's name server. A chat that has not arrived from your other
  devices yet (right after a restore) says so and takes no message until it is here.
- **The bar along the bottom** (as on Android): **chats**, **contacts** (online first,
  then by name; online / offline / request sent; a tap opens your chat) and
  **settings**: your account (name, username, Jami ID, state), your devices (this one
  first) and **Theme**: Omarchy's 23 themes, or **Same as my Omarchy desktop** (the
  default: your desktop Copper sends its theme when it starts, when it changes and every
  half hour; the phone takes it while copper is open). Light themes make the app light.
- **Pictures and files** in a conversation: pictures show in the chat (they come by
  themselves up to 50 MB, as on the desktop), other files show name and size and come
  on a tap; a tap on one that is here opens it (Quick Look: share, save, open in another
  app). **+** beside the message box sends photos and videos (up to 10 at once) or any
  file. Received and sent files are in the Files app under On My iPhone → copper → Copper.
  Photos go upright (as JPEG), so the desktop shows them the right way up.
- **Voice messages** play in the chat: a round play button, the level bars (tap, or drag
  along them, to move), the length, and the desktop's transcript under it ("more" for long ones). They
  come by themselves; one plays at a time, also with the phone on silent. With the message
  box empty, the **microphone** records one (copper asks for the microphone the first
  time): the time and level show, the arrow sends it, the bin drops it. It goes as .m4a,
  like Jami for Android's, so the desktop plays and transcribes it.
- **Audio calls**: the phone button at the top of a conversation calls (a group: everyone
  in it); a call fills the screen with the name, the time, **mute**, **speaker** and
  **hang up** (sound on your headset when one is connected, else the earpiece), and goes on with the screen locked. A call coming in while copper is open
  shows **answer** and **decline**; one call at a time (a second is declined).
- **Video calls**: the camera button beside the phone button calls with video. The other
  side's video fills the screen, yours sits in a corner (the arrows switch front and
  back camera); **camera** turns yours on or off, and turns an audio call into a video
  one. A video call coming in offers **answer** (camera off) and **with video**. Video
  calls go to the loudspeaker unless a headset is on. copper asks for the camera the
  first time. With a free Apple account the app opens for 7 days
after installing, and messages arrive only while it is open (no Apple push). Design:
`docs/design/08-ios.md`.

## One Feed with an editor (2026-12-29, branch `dev`)
- The Feed tab is one timeline with three views: **Everything**, **Stories and books**,
  **Newsroom**. The channels are now its topics: their conversations, recipes and posts are
  the same as before. A chip for each topic takes it in or out of the feed on this device.
- **First time**: "What do you want to follow?" with six topics to pick (they read feeds
  that cost nothing) or your own words. `copper feed start <topic>`.
- **The editor** (@copper) makes a plan each morning after the first run: a line to you and
  up to 4 assignments (none, 2, 4 or 6: Newsroom). One model call for the plan, one for each
  assignment. They become **pills** (short pieces on what you like) and **new ground**
  (close to it), which enter the feed only with two independent sources; with one they wait
  in the newsroom ("Show it"). `copper feed plan [now]`, `send <what>`, `cancel <id>`,
  `show <id>`, `a-day <n>`.
- **Newsroom**: the plan, topics (each written by @copper or by one of your agents, with its
  AI provider), what the editor noticed about you (keep it, or "not me"), your wishes, what
  was left out today, the model for each job and what it cost today.
  `copper feed interests | keep | forget | wishes`.
- **Books**: when a story has 9 pieces and dates do not help, the editor proposes chapters;
  "Make it a book", or keep the timeline; both ways at any time, nothing is lost. A book has
  its contents on the left and a page in the middle, and stays on the shelf: a new piece
  comes to the feed as a card of its own. "Suggest a chapter" sends a reporter.
  `copper feed book <story> | timeline <story> | chapter <book> <title>`.
- Dates before 1970 are kept.
- **Phone**: the same feed with topic chips (swipe left: not for me, right: dive in), a
  story on the whole screen, books page by page, and the newsroom of the computer the
  editor is on.

## Agents, tasks and AI providers (2026-12-29, branch `dev`)
- **AI providers** belong to a device (Settings › Devices, this device): Claude Code when it
  is installed, and local servers that speak OpenAI's chat API (llama.cpp, Ollama): type
  the address, pick a model; it is added once it answers a test question. Copper keeps no
  keys, and what a local server reads stays on the device.
  `copper provider [list] | add <address> [model] | test <id> | remove <id>`.
- **Agents** (Settings › Agents): an assistant, or a blank one with your instructions. Each
  is a contact with a Jami account of its own on this device; it answers only you, in its
  chat, and writes on the brown tint with the `agent` tag. Its card changes the name,
  description, AI provider and model, instructions (earlier versions can be restored) and
  tasks; Pause keeps it in Chats; Delete asks for a second click.
  `copper agent [list] | new | set | pause | resume | delete | task`.
- An agent reads and writes messages, and searches the web when its provider can (Claude
  Code). It opens no files and runs no programs.
- **Tasks**: ask in chat ("every Monday at 9, look for…") or add one in the card: every
  day, some days of the week, or once. A run missed while Copper was closed happens once,
  when it is back. Settings › Agents › All tasks lists them with the last result.
- Your other devices see the agents and their state (phone: Settings › Agents).

## First start and new devices (2026-12-29, branch `dev`)
- **Create an account:** a username (checked while you type; two free ones near a taken
  one; for good), and a display name that starts the same. Then GitHub, offered once:
  the badge on your profile and a first backup, its encryption password optional (the ⓘ
  says what it changes). "Not now" leaves both in Settings › Account.
- **I already have an account:** **Continue with GitHub** opens the backup (no question
  when it has no password), or **Use another device** shows a code: scan it with Copper on
  your phone (Settings › Devices › Add a computer), or paste it in Copper on a computer.
- **Add a device** (Settings › Devices): a code for a new phone to scan, good once and for
  2 minutes. From a terminal: `copper device-code` (prints it, and shows it in the window).
- With nobody in Chats yet, it offers three things: add a contact, create an agent, start
  your feed.
- A backup without a password (Enter twice when asked, or empty at the first start) is
  marked in the index and opens without asking.

## The Flutter app (D-29, started)

**Since 2026-12-29 (branch `dev`)** the phone has the desktop's look: the same fifteen
colour roles (tested against `crates/copper-theme/roles.txt`), Inter and Space Grotesk,
square areas, slanted avatars and main buttons; the torn edges, the ink shadows and the
round shape are gone. Four places at the bottom: **Chats**, **Feed**, **Contacts**,
**Settings** (one line for each section: account, devices, agents, appearance,
notifications, about). The theme is Copper's, one of the built-in ones, or your desktop's,
with its real colours even when it is one of your own.

**First start:** create an account (a username, checked while you type, for good; the
display name starts the same), or bring one you have: **Continue with GitHub** (the
backup), or **Use another device**: scan the code your computer shows, and the account
comes from there, from any network. The other way round, Settings › Devices › **Add a
computer** scans the code a new computer shows and sends it your account.

`COPPER_MOBILE_DEV=1 COPPER_MOBILE_MODE=release mobile/tools/build.sh apk` makes **Copper
Dev**, a build to try with an app id of its own, installed next to the Copper in use.

What follows is older; where it differs, the above holds.
`mobile/` is one app for both phones, Flutter screens on Copper's Rust crates with
libjami, id `io.github.zengardenlabs.copper.flutter` (it sits beside the apps above). It
restores your account from your GitHub backup (sign in shows a code; **Copy code and open
GitHub** copies it and opens the page to paste it in), lists your chats (names from the
contacts' profiles and the name server) and sends and receives messages. **Requests**
(someone adding you, an invitation to a group) show at the top of Chats with **Accept**
and **Decline**; an accepted one becomes a chat.
- **Chat info** (a tap on a chat's name at the top): its picture and title (a group's
  can be renamed), its members with their Jami IDs (a long press copies one), all its
  photos (a tap shows one whole, with Share) and files (a tap fetches or opens one), and
  **Remove contact**, **Block** or **Leave group**, each asked first. A group's info has
  **Add people**: tick contacts to invite (2026-12-15).
- A chat with unread messages has its picture's rim in verdigris (2026-12-15).
- **Mute** (a chat's info): for 1 hour, 8 hours, a day, a week or until switched off; its
  messages make no notification but still count as unread, and Chats shows a crossed bell
  beside it. Kept on this phone only (2026-12-15, durations 2026-12-17).
- **Forward** (long press on a message): tick one or more chats. The text goes with a
  first line "↪ Forwarded from <name>" (the phone shows it as a label above the text; the
  desktop and other Jami apps show the line); a file, once on the phone, goes after that
  line (2026-12-15, the mark 2026-12-17).
- **Accounts** (Settings): the accounts on the phone, a tap switches to one (its chats,
  calls and notifications; the others wait until you switch back, their unread
  messages are there then). **Add account** restores another one from your backup on
  GitHub; accounts already on the phone are marked. The choice is kept. Every account's
  chats stay loaded and up to date, so switching shows them as they are (2026-12-17).
- **Your profile**: Settings starts with your picture and name; **Edit** changes the name
  and picks a picture from the library, then **Move and zoom** frames it (drag, pinch; the
  circle shows what contacts see; Use) or removes it. Contacts get it, as
  from the desktop (2026-12-15).
- **Search** (the magnifier beside Chats' title): chats by name, a member's name or the
  start of a Jami ID. @copper's live chat stays on top of Chats, as on the desktop
  (2026-12-15).
- **Older messages**: a chat opens with its latest messages; scrolling up brings the ones
  before, 50 at a time, back to the first (2026-12-15).
- **Unread and read**: a chat with unread messages shows their number on the accent, its
  time in the accent too; opening it (or replying from a notification) marks it read, on
  your other devices as well. The count is Jami's own, so it survives a restart. Under
  your messages, as on the desktop: ✓ sent, ✓✓ on their devices, ✓✓ in the accent once
  read (in a group once everyone has), a red ! if it failed (2026-12-14).
- **Replies and reactions**: a long press on a message offers six emojis (👍 ❤️ 😂 😮 😢
  🙏), **Reply** and **Copy**. A reply shows who and what it answers above the box (✕
  makes it a plain message again) and, once sent, at the top of its bubble. Emojis show
  under the message with their count, yours framed in the accent; a tap on one adds the
  same, or takes yours back. They are Jami's own, so the desktop and Jami's apps show them
  (2026-12-14).
- **Cards**: @copper's posts and stories show as cards in a chat, as on the desktop: what
  and where from, the picture, the title (a tap opens it), the summary (a tap shows all),
  a story's latest steps, why @copper picked it, and its links; the chat list shows its
  title. Replies to a card are its comments, as on the desktop: under the card **Comment**
  (or "3 comments") opens them with a box to write one ("@copper" in it asks @copper);
  they do not show in the chat itself. Reactions work as on any message (2026-12-15).
- **Feed** (the button beside Chats' title, once you follow a channel of @copper): the
  cards of all your channels, newest first, a story once in its newest version; 👍 and 👎
  under each teach the channel (as on the desktop), and its comments open there. The list
  button opens a channel as a chat. Channels no longer show in Chats (2026-12-15).
- **Typing**: "typing…" shows under the name in a chat and in its row in Chats while
  someone writes; they see the same while you write (2026-12-15).
- **Edit and delete** your own messages from the same long press: **Edit** puts the text in
  the box (✕ keeps it as it was) and the bubble then says "edited"; **Delete** asks first and
  removes it for everyone ("message deleted" stays in its place; a file is withdrawn).
- **New chat** (**+** in Chats): type a username, a Jami ID or a GitHub name (`gh:alice`:
  the accounts listed in their public copper.json, with ✓ github.com/alice) and **Add**:
  the chat opens at once and they get a request; your messages reach them once they
  accept. Someone you already talk to shows **Open**. **New group**: a title and some of
  your contacts, each invited. At the bottom your username and Jami ID, with **Share**
  (a long press copies the ID).
- **Copper's look** (the phone shapes discussion, as Android 0.1.0.dev14–16): Copper's
  dark theme by default (cupric ground, violet and cupric bubbles, copper rims), Google Sans,
  the torn **CHATS** title with speed lines, and one shape for the whole app, chosen in
  Settings → **Shape**: **slanted** (the default: avatars, buttons and bubbles lean and are
  torn, each its own way and the same way as in the Kotlin app, with a hard ink shadow
  under avatars, buttons and your bubbles) or **round** (circles and soft corners). Chat
  rows on two lines beside a large avatar with a copper rim (a contact's own picture from
  their profile fills it; their initial on a copper, verdigris, cupric… ground else); the new chat button floats
  over the list; the conversation's header shows the avatar in the app's shape. A copper
  **wire** runs round the screen: verdigris sweeps round when a message is notified, copper
  runs round once when you send one, blue circles during a call, red pulses while a voice
  message records. Settings also offers your desktop's theme and Omarchy's 23; the sliders
  in Chats open Settings: your account (name, username, Jami ID, a long press copies it,
  state), your devices (this one first, updated when one is linked or revoked), then the
  theme (only the active one; a tap opens the list) and the shape. Copper's icon.
- **Photos and files**: pictures show in the chat (they come by themselves up to 50 MB),
  tap one for the whole picture (pinch to zoom, share or save); other files show name and
  size, come on a tap, and a second tap opens them in another app or saves them. **+**
  beside the message box sends a photo from the library, one from the camera, or files.
  Photos go upright, so the desktop shows them the right way up.
- **Voice messages** play in the chat: a round play button, the level bars (tap or drag
  along them to move), the time, and the desktop's transcript under it ("more" for long
  ones); they come by themselves, one plays at a time, also with the phone on silent.
  With the message box empty the **microphone** records one (the time and level show;
  the arrow sends it, the bin drops it); it goes as .m4a, which the desktop plays and
  transcribes.
- **Notifications** (Android): a message or a request while Copper is closed or in another
  conversation, one notification per chat with its unread messages and **Reply**; a tap
  opens the chat. Copper stays connected in the background (the quiet "Copper is connected"
  notification, which you can hide in Android's settings) and starts with the phone. The
  first start asks to notify and to always run in the background: allow both, Copper has no
  push. On some phones (Xiaomi, Huawei…) also allow it to start by itself in the phone's
  own battery or autostart settings.
  On the phone Copper goes through Jami's DHT proxy (dhtproxy.jami.net) rather than being
  a DHT node itself, so the standby battery lasts: a full node emptied it in a day.
- **Notifications on the iPhone**: the same, while Copper is open and for half a minute
  after you leave it. After that iOS wakes Copper now and then (every 15 minutes at best,
  often less: iOS decides) to fetch what came and notify, so messages can come late. A
  free Apple account gives no push.
- **Calls** (Android, audio): the phone button in a conversation calls it; a call rings
  with your phone's ringtone and shows over the lock screen with **Answer** and
  **Decline**. While talking: **Mute**, **Hang up**, **Speaker** (the earpiece otherwise,
  the screen off against your ear); leaving the screen keeps the call, its notification
  brings it back and hangs up. One call at a time; when the person you are talking to
  calls again (their side of the call ended, or another of their devices took it), your
  call ends and theirs rings instead of hearing busy. Bluetooth headsets come later.
- **Video calls** (Android and iPhone): the camera button in a conversation calls with video; a call
  that offers video rings with **Voice** and **Video**. The other side's video fills the
  screen, yours is small in the corner (tap it, or **Flip**, for the other camera);
  **Camera** turns yours off and on, and turns a voice call into a video call. Video calls
  start on the loudspeaker, and the screen stays on while the other side's video shows. A
  laptop's wide picture shows whole on an upright phone. Both phones send 1280×720 at 30
  pictures a second with their own hardware encoder (2026-12-14). On the desktop, Copper
  encodes video with the GPU when the camera's size suits it (1280×720, 1920×1080: sizes
  in steps of 8) and in software otherwise (960×540, a screen shared through the portal):
  libjami's GPU path sent no video at all for other sizes (2026-12-14). Settings → Video
  marks those resolutions "software", with a note on what that means.
- **Calls on the iPhone** (audio): the iPhone's own call screens (CallKit). A call rings
  like a phone call, full screen over the lock screen or a banner on an unlocked phone,
  with **Answer** and **Decline**; while talking, the green indicator, and **Mute** and
  **End** on the iPhone's call screen as in Copper's. It reaches the iPhone while Copper
  runs (open, or the half minute after you leave it); with Copper closed it cannot (no
  push without a paid Apple account). If the iPhone turns the call away (a Focus), Copper
  rings itself or shows a notification with Answer and Decline. The screen goes dark
  against your ear, and the call goes on when the phone locks.

## Log
- dev (2026-12-29): a new look, on the branch `dev` ("Copper, screen by screen"): Copper's
  own theme and fonts, themes chosen in Copper (settings → appearance, `copper theme`,
  `accent`, `font`, `text-size`), text boxes by who wrote, slanted avatars and main
  buttons, settings in nine sections. The icon's dot is verdigris. The setting for rounded
  corners is gone. The phone app has the same look and four places. A new device joins by
  scanning the code another one shows (`copper device-code`; `copper_jami::join`), and a
  phone adds a computer by scanning its code.
- 0.6.0.dev12 (2026-12-17): your newest picture and name stay on every device of an
  account. Jami took the copy written last on disk, and a device that had just received
  an old picture sent it back as the newest (a phone's new picture came back old after a
  restart). Copper writes each edit's time in the profile and puts the newest edit back.
  Phones, same day: a video call from an iPhone shows at full size on the other side from
  the start; it began as a small picture in the middle for about 15 s (libjami sent an
  upright camera as a landscape 640×480 while the bitrate was low).
  On Android 14 and later, a call keeps its sound both ways when the screen goes off
  (Android cut a background app's microphone: Copper's service now also holds the
  microphone and camera during a call).
  Phones run cooler in calls: libjami kept one processor core busy for the whole call once
  the other side's bandwidth feedback came in (the iPhone got hot within two minutes).
- 0.6.0.dev11 (2026-12-13): an invitation to a group whose only other member is someone
  you already chat with (a group made on the phone with you) shows in Chats; it was taken
  for a duplicate of your chat with them and hidden, before and after accepting.
- 0.6.0.dev10 (2026-12-11): **Joma is now Copper** (D-33): the app, the `copper`
  command, the window, the launcher, the tray icon and @copper. The first start moves what
  Joma left: `~/.config/joma`, `~/.cache/joma` and `~/.local/share/joma` become `copper`,
  the old launcher entry, login unit, Super+Alt+M block and tray pin are replaced. Still
  read from devices and files of before: `application/x-joma-…` messages, cards marked
  `⟦joma⟧`, `.jomabk` backups and the `joma-backup` repo, `X-JOMA-GITHUB` profile lines,
  `joma.json` gists (renamed when Copper writes yours), @joma in comments. Phone apps:
  `io.github.zengardenlabs.copper` (a new app: restore from the GitHub backup).
- 0.6.0.dev9 (2026-12-10): a picture in a chat shows as a picture: a box saying
  "downloading…" until it is here, then only the picture (the file line no longer stays
  over it); a click opens the viewer.
- 0.6.0.dev8 (2026-12-08): a channel's recipe opens only from **edit channel** (with
  edit, @copper, hide); the window's ✕ over a Feed panel closes the panel; every card says
  its dates (news published and found, stories updated, always with the day), on the
  phone too (Android 0.1.0.dev13); `copper ui feed-channel:<name>|feed-recipe`.
- 0.6.0.dev7 (2026-12-08): the Feed's cards keep their height again (news in Now were
  squeezed and cut, unreadable, in 0.6.0.dev6).
- 0.6.0.dev6 (2026-12-08): dates on every source (read from the page when missing),
  old items never posted as news, undated ones marked with "mark as outdated"; news and
  stories: timelines that grow, late finds (◷) at their date, corrections, research,
  followed topics, weekly digests, archive, merge; the Feed tab's now, stories and catch
  up, not for me with undo, dive in; corners square or rounded (`copper corners`).
- 0.6.0.dev5 (2026-12-03): cards in any chat (the card button beside attachments): reacted
  to and commented on, their comments a thread on the right; the live chat is a plain chat
  again (no thread list), @copper answering in it and in its cards' comments; `copper card`;
  `copper chat` gives message ids.
- 0.6.0.dev4 (2026-12-03): a channel's recipe opens and closes, and is edited in a form
  (no more JSON file); the header's edit talks to @copper; notifications show the sender's
  picture with Copper's logo, @copper's show the logo; channel posts count as unread and do not
  notify.
- 0.6.0.dev3 (2026-12-03): @copper's channel chat moved into the Feed tab's right panel
  (new channel, change, @copper); Chats has its live chat instead, with threads: ask about
  a topic, get an answer with sources or a story card; `copper feed ask`, `copper feed threads`.
- 0.6.0.dev2 (2026-12-03): @copper is named after its owner ("copper · Dario"), so two people's
  @copper differ; comments still call it with @copper.
- 0.6.0.dev1 (2026-12-03): the Feed tab and @copper (discussion 2026-12-03-feed): channels
  made by talking to @copper, run on a schedule over HN, Reddit, YouTube, blogs, GitHub and
  web searches with Claude Code (a model per role), cards with pictures and stories, 👍 👎,
  comments and @copper in them, recipes with learned lines and undo, invite to follow,
  usage per channel; `copper feed`.
- 0.5.5.dev1 (2026-12-02): read receipts: ✓ sent, ✓✓ delivered, ✓✓ in the accent once
  read, after the time of your messages (`ticks` in `copper chat`); coming back to the window
  with a chat open marks it read.
- 0.5.4 (2026-12-02): video messages record: the camera starts first with a square preview
  above the message box ("starting the camera…"), the recording begins on its first
  pictures (started cold, the recorder never wrote a file), send and cancel; a camera that
  sends nothing says so. The release of 0.5.4.dev1 to dev14 below.
- 0.5.4.dev14 (2026-12-01): video messages square, the picture filling it and centred (a
  phone's tall video cut equally above and below, a wide one at the sides), the still and
  the playing video alike; videos sent as files stay as they are.
- 0.5.4.dev13 (2026-12-01): recording a video message works: the camera is started for
  the recorder (as the Jami app does with its preview), else no file was written and
  sending said it was missing; a recording that was not written says so.
- 0.5.4.dev12 (2026-12-01): video messages in a hexagon (replaced in 0.5.4.dev14).
- 0.5.4.dev11 (2026-12-01): new folder: **create** and **cancel** buttons, and Enter works
  after choosing who edits (the click took the keys from the name); the logo a tenth bigger
  in the tray.
- 0.5.4.dev10 (2026-12-01): the logo, redrawn: a white square with rounded corners cut by
  the spiral, a bigger dot (4×4 cells) in the status colour, a cell of margin round it;
  the icons, the tray and the Android drawables.
- 0.5.4.dev9 (2026-12-01): the chat tells what was added to the conversation's folders: a
  coloured line per folder made or files dropped (several files: one line that opens into
  the list); a click opens the folder at the file. `copper files put`.
- 0.5.4.dev8 (2026-12-01): the logo as drawn: white shapes on transparent, centred (an
  empty column each side), the dot in the status colour in the tray (lavender in the
  app icon); the icons, the tray and the Android drawables.
- 0.5.4.dev7 (2026-12-01): selecting text in the message box (and every input): drag with
  the mouse, Shift+click, double click for a word, triple click for a line, Ctrl+Shift+←/→
  by words; Ctrl+←/→ moves and Ctrl+Backspace/Delete deletes a word.
- 0.5.4.dev6 (2026-12-01): the new logo (drawn in Copper's Draw, `assets/copper-logo-v3.png`):
  the app icon, the launcher, the tray and the Android drawables.
- 0.5.4.dev5 (2026-12-01): a conversation's files, one view from the chat and in the files
  tab: **Chat** (every file sent, sortable by name, owner, kind, size and date, download
  icon for those not here) and folders added next to it with **new folder** (shared with
  the members: Only I edit by default, or Everyone edits), sub-folders, **open in file
  browser**; files dropped on Chat are sent in the chat; "received" left the files tab;
  received files download by themselves up to 50 MB (was 200). `copper files folder`.
- 0.5.4.dev4 (2026-12-01): **Draw**: the pen's width (1 to 8 cells, also for the eraser and
  the shapes); **save image** asks where and under which name; `copper drawing pen|save`.
  `copper close` now really closes the window (`copper ui close` closes overlays again).
- 0.5.4.dev3 (2026-12-01): a **✕** at the window's top right hides it to the bar, or quits
  Copper when settings → about → window ✕ says so; settings' own ✕ became back.
- 0.5.4.dev2 (2026-12-01): Turtle!: an **end repeat** / **end if** block steps out of
  the loop (one level per click), and a ▸ line shows where the next block goes.
- 0.5.4.dev1 (2026-12-01): a conversation's files from its header (and from Contacts):
  its kinds as folders, the newest files, the members' synced folders; drop files to add
  them to your synced folder without a message; `copper files chat`, `copper files add`.
- 0.5.3 (2026-12-01): stable release of 0.5.3.dev1-19: the four-entry rail (chats,
  contacts, files, settings), accounts, devices and agents in settings, Draw and Turtle!,
  folder sync with contacts and conversations, the files view, GitHub identity, backup and
  restore (gh or Copper's GitHub App), Superwhisper transcription, the compact panel's phone
  layout; first release from zengarden-labs/copper-messenger.
- 2026-12-01: the repository moved to github.com/zengarden-labs/copper-messenger and is
  documented for others (README with screenshots, THIRD_PARTY.md, `install.sh`); `copper
  accept` also takes the sender's Jami ID.
- 0.5.3.dev19 (2026-12-01): your picture opens your account in settings, with change
  avatar, **rename**, choose a username and become invisible as buttons; chosen things show
  like the rail everywhere (accent on a lighter fill).
- 0.5.3.dev18 (2026-12-01): accounts, devices and agents on the same ground as the rest of
  settings, a hairline between the list and the details.
- 0.5.3.dev17 (2026-12-01): **Draw** (was draw pixels): grid size slider (8-128), line, box
  and circle, undo and redo, save image; **Turtle!**: blocks with repeat and if, expressions,
  an animated turtle, ten examples; `copper turtle`; "change avatar" in the menu.
- 0.5.3.dev16 (2026-12-01): contacts before files in the rail (Ctrl+2 contacts, Ctrl+3
  files); a dock icon for "back to the panel"; accounts, devices and agents are settings
  sections in two columns; keys work again after opening files or settings.
- Android 0.1.0.dev5 (2026-12-01): the bar with files and your picture, contacts with
  quick chat and call, the files screen, Account and Devices in settings, square
  avatars, transcripts under voice messages, 24-hour times, presence in the header.
- 0.5.3.dev15 (2026-12-01): the rail keeps four entries (and voice messages fit the compact panel): chats (Ctrl+1), files (Ctrl+2),
  contacts (Ctrl+3), settings (Ctrl+4). Contacts lists the people you were last in touch
  with first (starred on top), one line each with a chat and a call mark (red: the last
  call was missed), the time, and quick chat and call; a click on the row shows every
  action. Calls and shares running now sit at the top of contacts. Accounts, devices and
  agents open from settings (Ctrl+5, 6, 7), with "‹ Settings" to go back.
- 0.5.3.dev14 (2026-12-01): bigger rail icons (22 px) in the bright text colour, the open
  section in the accent; Accounts says **link to GitHub** / **unlink**.
- 0.5.3.dev13 (2026-11-28): a test profile never calls the real Superwhisper.
- 0.5.3.dev12 (2026-11-28): keys in the files view (not tried on screen yet).
- 0.5.3.dev11 (2026-11-28): backups keep the synced folders; after a restore, set them up
  again from files (`copper sync restored`).
- 0.5.3.dev10 (2026-11-28): whisper.cpp removed: Superwhisper is the only engine.
- 0.5.3.dev9 (2026-11-28): your devices tell each other what they transcribe; settings
  and `copper transcription` list them; a device that transcribes for all is waited for.
- 0.5.3.dev8 (2026-11-28): files view: conflicts (keep this / keep the other), delete to
  the trash; folder admins and "everybody writes" (`copper sync admin`, `copper sync write
  <folder> all on`).
- 0.5.3.dev7 (2026-11-28): the compact panel takes the phone's layout: the tabs along the
  bottom, hidden inside a conversation (not seen on screen yet: the host's screen was off).
- 0.5.3.dev6 (2026-11-28): the desktop tells your devices its Omarchy theme (copper for
  Android 0.1.0.dev3 follows it); Android 0.1.0.dev3: Omarchy's themes on the phone,
  restore from the GitHub backup.
- 0.5.3.dev5 (2026-11-28): transcription as agreed: new messages by themselves, older ones
  with cc, video subtitles behind cc, long transcripts folded; your voice messages carry
  their transcript (a 📝 reply); a device can transcribe for all your devices; `copper
  transcribe`, `copper transcription`.
- 0.5.3.dev4 (2026-11-28): folders shared with contacts and conversations (offers, join,
  readers and writers, a conversation's files sorted into sub-folders); the files view
  (Ctrl+7); `copper files`, `copper sync share|offers|join|write|device|leave`, `copper add|
  requests|accept`.
- 0.5.3.dev3 (2026-11-28): sign in with Copper's GitHub App when there is no gh (a code
  to type on GitHub); back up now from Accounts; optional automatic daily backups with
  the password in the system keyring; `copper github signin`, `copper backup auto`.
- 0.5.3.dev2 (2026-11-27): the ✓ GitHub badge: show yours from Accounts (a public gist
  lists only the accounts you choose), see your contacts' in the conversation header, add
  people with `gh:<name>`, and an offer to add the new account when someone you added by
  GitHub name moves; `copper github publish|unpublish|find|add`.
- 0.5.3.dev1 (2026-11-27): restore from your GitHub backup on the welcome screen (pick
  the accounts, one password); devices that join your account from a backup or another
  device are shown as new, to keep or revoke; `copper devices`, `copper devices keep`; the
  welcome card flat like the rest.
- 0.5.2 (2026-11-27): a quieter look, like Flux: an icon rail on the left in place of the
  tab strip (names and keys in tooltips), square everywhere (Hyprland rounds the
  window), areas set apart by their fill, selection as a lighter fill, the accent only
  for unread, played and on; white icons drawn at 2 px; flat messages (yours on a warm
  tint); a one-line chat header; the message field without a frame and with a **send**
  button; the corners and version settings are gone (the version is in settings → about).
- 0.5.2.dev14 (2026-11-27): voice messages like the Jami app's (play button, bars,
  jump by click); video messages play in the bubble with subtitles from their transcript,
  and fill the window from the corner button; the chat follows a message that grows.
- 0.5.2.dev13 (2026-11-27): voice messages come, play and are transcribed by
  themselves (an `.m4a` from Jami for Android sent before this device joined showed only
  *download*); automatic transcription uses superwhisper when it works offline.
- 0.5.2.dev12 (2026-11-27): `copper backup` / `copper restore` (encrypted, one password asked
  in the window; to your private GitHub repo through gh, or to a file; tested with files
  between two test profiles, not yet against GitHub); password fields show stars; a
  Syncthing left by a killed Copper is stopped at the next start.
- Android 0.1.0.dev2 (2026-11-27): the desktop's 0.5.2 look on the phone: square
  everywhere, the Omarchy theme of the desktop it was built on, flat bubbles (yours
  with a little accent), white icons, a chosen filter as a lighter fill.
- Android 0.1.0.dev1 (2026-11-27): the first APK, Jami Android with copper's skin (see
  "On the phone").
- 0.5.2.dev11 (2026-11-27): folder sync between your own devices (Copper's own Syncthing
  over Jami tunnels; tested between two linked test profiles: a folder with a 3 MB
  file arrived on the other device in 5 s, an edit came back in 12 s, local network);
  connection info on contacts and devices and `copper
  connections` (path: relayed, Tailscale, local, direct; tested between two throwaway
  accounts, which connected over the local network); received files up to 200 MB
  download by themselves (was 20 MB).
- 0.5.2.dev10 (2026-11-17): the panel under the bar: pictures fit their bubble, settings
  show their sections as icons.
- 0.5.2.dev9 (2026-11-17): a GIF picker from your own folder.
- 0.5.2.dev8 (2026-11-17): transcribe a voice message (whisper.cpp on this machine, or
  superwhisper if chosen). The steps around the engine were tested with a stand-in:
  whisper.cpp is not installed on this machine, and superwhisper was not called.
- 0.5.2.dev7 (2026-11-17): an incoming call is asked about over the window; the call's
  buttons are one bar (floating over the picture when there is one: that part is not
  yet seen with a real video).
- 0.5.2.dev6 (2026-11-17): a picture viewer inside Copper.
- 0.5.2.dev5 (2026-11-17): reply to a message, react to it, edit and delete your own.
  Fixed: an edited message showed its old text (also messages edited in the Jami app).
- 0.5.2.dev4 (2026-11-17): update notice in the tab strip, update and restart from
  settings → about (through mise), stable or pre-release channel. Tested with a made-up
  release list; the install itself waits for a real newer release.
- 0.5.2.dev3 (2026-11-17): settings as a page with sections; rounded corners on every
  box; contacts rows like the chat rows; a long conversation no longer pushes the
  message field out of its panel.
- 0.5.2.dev2 (2026-11-17): the person
  sharing can use the laser and the pen too (**laser**, **pen** and colours in the
  share strip; the pointer then draws on the shared screen, a right click there gives it
  back); **screenshot** on both sides saves the shared screen with the drawings in
  `~/Pictures/copper` and sends it to the conversation; `copper draw
  laser|pen|off|clear|shot`.
- 0.5.2.dev1 (2026-11-17): the new look, first part: tabs in a strip on top, the list
  and the conversation as tiles, bubbles, one message field with its tools inside, a
  menu on your picture and one on the conversation (⋯), no top bar or status line, F1
  for the keys; settings: rounded or square corners, version shown or hidden.
  `copper ui <part>` opens a part of the interface from a script.
- 0.5.2.dev0 (2026-11-17): Copper draws its own icons (thin lines, one grid) instead of
  the terminal font's glyphs, so they look the same with any font and sit centred;
  borders are hairlines on every theme. First step of the restyle
  (`docs/discussions/2026-11-16-interface.qmd`).
- 0.5.1 (2026-10-31): `@youtube <search>` shares five results in the conversation;
  watching together in any conversation (groups too) with a queue and votes (half of
  the participants decide; two people both command); tighter sync for streams.
- 0.5.0 (2026-10-31): watching together (mpv on both sides, kept in step);
  discussions on agents, watching together, transcription and GIFs.
- 0.4.6 (2026-10-31): laser pointer and pen on a shared screen, shown on the sharer's
  screen; clear on both sides.
- 0.4.5 (2026-10-31): voice and video messages (record, send, play with mpv); an
  emoji picker; YouTube search from the message box and link previews.
- 0.4.4 (2026-10-31): settings: audio devices, noise and echo removal, automatic gain,
  camera and its mode, call quality, the share's frame rate.
- 0.4.3 (2026-10-31): a rail of tabs on the left (chats, calls, contacts,
  devices, accounts, agents; Ctrl+1…6); Calls lists what runs now and past calls and
  shares; Devices explains linking with the commands to run; Accounts holds the open
  account, the others, create / log in with another device; Agents is a placeholder.
  A linked account learns its username from the name server instead of asking for one.
- 0.4.2 (2026-10-31): profile pictures (choose a file, or draw one in pixels), shown
  for everyone in lists, headers and messages; a cleaner look: centred icons, one
  button height, list rows with avatar, time and unread badge, grouped header actions.
- 0.4.1 (2026-10-31): paste or drop pictures and files (they wait above the composer); pictures
  show in the conversation; the conversation stays at its end while pictures load.
  Share an area of a screen (area… draws it with slurp); the bar under the
  stage resizes it against the chat; a stage that takes the window hides the contact
  list too.
- 0.4.0-rc.6 (2026-10-30): desktop share: choose a screen or a single window (with
  thumbnails), change it while sharing, a live preview of what you share; the viewer
  zooms (fit, fill, 1:1, wheel), pans, follows the pointer and goes full screen (F11,
  double click). F11 is now full screen; the stage alone in the window moved to
  Ctrl+Shift+Enter.
- 0.4.0-rc.5 (2026-10-30): several accounts on one machine: switch (Contacts → other
  accounts, `copper account <name>`), create or link another, remove one.
- 0.4.0-rc.4 (2026-10-30): your devices (Contacts → you): link a new device with a code
  or QR (`copper link`, `copper link-device`), rename, revoke; your devices see each other's
  presence. Copper runs in `~/.cache/copper` (Jami leaves link files in the working
  directory); `copper send-file` takes relative paths.
- 0.4.0-rc.3 (2026-10-29): the contacts tab (quick buttons, star, drag to reorder,
  block and unblock, remove); starred chats stay on top in the order you drag them to;
  deleting a chat's history no longer deletes the contact; `copper block`, `copper unblock`.
- 0.4.0-rc.2 (2026-10-29): Copper opens as a floating, centred window instead of a tiled
  one; started over SSH it says how to start it instead of crashing.
- 0.4.0-rc.1 (2026-10-29): Copper lives in the tray (status dot, menu) instead of a bar
  plugin; the compact panel under the bar, pop-out to the full window and back; `copper
  toggle`, `copper --hidden`; the setup banner (pin in the bar, Super+Alt+M, start at
  login); launcher and icons written by Copper itself; installable with mise.
- unreleased: the v2 logo (app icon: the j with its lavender dot on black); the bar
  icon's dot shows the status (online, unread, offline, invisible).
- 0.3.0 (2026-10-28): presence between Copper users (active, away, seen) and invisible mode;
  removing contacts (a removed list to restore from or delete for good);
  usernames (at account creation, or "choose a username"); contacts see your
  name instead of your ID (the missing profile is written; received profiles are read
  from the file the daemon names).
- 0.2.0 (2026-10-25): remote video in calls works (it crashed Copper); the version next to
  "copper" in the top bar; a green dot on online contacts in the list; a paused Copper also
  stops a desktop share in progress.
- 2026-10-25 night: desktop share without a call (falls back to a call with the
  microphone off for peers without Copper), `copper watch`; the pixel-art icon (app and bar,
  configurable unread colour on the j's dot); the `copper quick` window and the quick
  messages under the bar chat are gone.
- 2026-10-25 night: Copper pauses while the Jami app runs, also when it opens after Copper
  (before, both ran on the same data); a message the daemon drops says "not sent" and
  its text returns to the draft.
- 2026-10-25 evening: receiving files (`~/Downloads/copper/`, automatic up to 20 MB);
  closing the window keeps Copper running; `copper quit`; the bar icon is the Copper hexagon
  in the theme's accent colour.
- 2026-10-25: presence (online dots), quick chat in the bar widget, calls, desktop share
  and files from the bar and the CLI; file transfers (send); the neon hexagon icon and
  launcher; `scripts/install.sh`; GPU tiers for the share (the Intel GPU encodes when
  the display GPU cannot), `copper probe`.
- 2026-10-25: first build. libjami bridge, Omarchy-styled GPUI interface, messages,
  requests, calls, Copper desktop share over a Jami tunnel (verified between two test
  profiles), portal fallback, Quick Messages (window, popup, CLI, bar plugin).
