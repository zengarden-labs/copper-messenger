# The feed and @copper

Discussion: [2026-12-03-feed](../discussions/2026-12-03-feed.qmd). Built in 0.6.0.dev1
(desktop). Code: `crates/copper/src/feed/`, `render/feed.rs`.

- **@copper** is a Jami account of its own on the owner's machine (`feed::State::agent`,
  `$XDG_CONFIG_HOME/copper/feed/<owner account>.json`), no username: its name is only a
  profile name, "copper · <owner's name>" (it follows the owner's renames), so two people's
  @copper differ; nothing is registered anywhere. Comments call it with "@copper". Copper hides it from the
  account lists (`feed::user_accounts`); the Jami app still lists it. It adds its owner as
  a contact: their conversation is the channel chat, shown in the Feed tab's right panel
  (not in Chats). Copper accepts what @copper sends its owner without asking.
- **The live chat** (`State::live`, description `copper live · <owner>`, title "copper") is a
  conversation @copper starts, pinned on top of Chats. @copper answers what the owner writes
  there (chat model, web tools: text with sources, or a story card); a comment on a card
  (a reply to it) is answered in that card's comments.
- **Threads are cards** (user, 2026-12-03): any chat can post a card (`view::CardForm`);
  replies to a card are its comments, shown beside the chat, not in it.
- **A channel** is a conversation @copper starts, the owner a member, its description
  `copper channel · <owner uri> · <prompt>` (followers see whose it is). Channels are not in
  Chats; Feed lists them. Invite = @copper adds a contact to it (they follow it).
- **Cards** are text messages: words for Jami apps, then a last line `⟦copper⟧{json}`
  (`feed::Card`): post, story, draft, recipe, change. Comments are replies to a card;
  👍 👎 are reactions.
- **Recipe** (`feed::Recipe`): name, prompt, looks for, skips, sources, learned, times,
  max posts, models, who may call @copper. Kept on the machine that runs it, with its
  history for undo; posted into the channel when made or changed, so followers read it.
- **A run** (`feed::run`): collect without a model (HN Algolia API, Reddit JSON, YouTube
  channel feed, RSS/Atom, GitHub releases atom; Reddit refuses some places without its API
  key, so those become web searches) → the scout scores (no tools) → the writer reads and
  writes posts and stories (web fetch) → pictures from the source or the page's og:image →
  posted. URLs judged are remembered (2000 per channel).
- **Models**: Claude Code run headless (`claude -p`, `feed::llm`), one model per role
  (scout haiku, writer sonnet, chat sonnet by default), JSON schema answers. Locked down:
  `--tools` web search and fetch only (none for scoring), `--strict-mcp-config`, local
  settings in an empty directory, no session kept. Not ACP: one model per call was
  simpler headless. Usage per call in `$XDG_DATA_HOME/copper/feed/<account>-usage.jsonl`.
- **The chat**: the board's words (`new channel`, `run all now`, `channels`, `usage`,
  `create`/`try` on a draft) are handled without a model; anything else goes to the chat
  model, which answers with a reply and an action (draft, update, run, pause, resume,
  delete). `@copper` in a comment: answer in the thread with sources, `find_more` posts
  marked "asked for", more/less/sources change the recipe (a change card with undo).
  Reactions (3 or more) teach `learned` lines after a run.
- **Editing**: the recipe's form (`feed::view::RecipeForm`) edits a copy; save goes
  through `Agent::edit` (history, change card) and renames the conversation.
- **Notifications** (`notify.rs`): the sender's picture with the logo in a corner, made
  once into `$XDG_CACHE_HOME/copper/notify/`; @copper's with the logo; channel cards quiet.
- **Tests**: a test profile never runs the real Claude Code (`COPPER_TEST_AGENT=1` with a
  stand-in `claude`); `COPPER_FEED_FIXTURES=<dir>` reads sources from files.
- **Dates and stories** (discussion [2026-12-08-timeline](../discussions/2026-12-08-timeline.qmd),
  0.6.0.dev6): `sources::page_date` reads `article:published_time`, JSON-LD
  `datePublished`, `uploadDate`, `<time datetime>` for undated items (25 a run, in
  parallel); the scout's web search returns dates too. `run::collect` keeps old items
  (`Recipe::fresh_days`, 7) marked OLD in the writer's list: only story entries.
  `cards_from` drops news made only of old items; `Card::date`, `undated`, `Link::date`.
  A story is `Kind::Story` with a `story` id, `origin` (event, topic, question, digest),
  `entries` (date, title, text, links, found, mark) and `log`; each update is a new
  message (the feed shows the newest version per id, comments gathered from all).
  `feed::story` places entries (late = more than a day before the newest), dedupes,
  merges, compares titles for merge suggestions. `State::stories` keeps them with where
  they go (a channel, or the live chat for research and topics), which channels may add
  to them, how often @copper looks again (`run::refresh`, research model) and their
  message ids (delete = empty edits). `State::archive` and `posted` (by channel, capped)
  feed digests (`run::digest`) and research. Comments on a story may return `entry`
  (added, or ✎ with `fix`). Reactions: 👎 = not for me (hidden from Now), 🕰 = outdated
  (counted in `State::undated`), 👀 = later (out of the deck).
- The phone app (Flutter) shows cards as cards, their comments in a sheet (`lib/card.dart`,
  `conversation.dart`'s `CommentsSheet`), and a Feed screen (`screens/feed.dart`: the
  channels' cards newest first, a story once; channels found by their description and kept
  out of Chats), 2026-12-15. Not on the phone: making or editing channels (the desktop).
- Not yet: threads in any chat
  (discussion question 11's note); a public directory; a ranking across channels.
