//! Copper: a Jami client for Omarchy.
//!
//! `copper` opens the window (or raises the running one). Closing the window hides it and
//! Copper keeps running in the background (see `hypr`); Ctrl+Q quits. The other commands talk to the
//! running Copper: `copper quick --json` prints what the Omarchy bar plugin shows,
//! `copper send <to> <text>` sends a message.
//!
//! `COPPER_PROFILE=<dir>` runs Copper on its own Jami data under `<dir>` (tests, a second
//! identity); without it Copper uses Jami's own data, shared with the Qt client.

mod agents;
mod agents_ui;
mod app;
mod avatar;
mod backup;
mod composer;
mod conninfo;
mod desk;
mod feed;
mod github;
mod hypr;
mod ipc;
mod keyring;
mod media;
mod notify;
mod onboard;
mod model;
mod player;
mod presence;
mod providers;
mod seen;
mod setup;
mod shares;
mod signin;
mod stage;
mod sync;
mod tray;
mod turtle;
mod watch;
mod render;
mod theme;
mod ui;

use gpui::{px, size, App, AppContext, Application, Bounds, KeyBinding, TitlebarOptions, WindowBounds, WindowOptions};
use copper_quick::ipc::{request, Reply, Request};

use app::*;

const USAGE: &str = "usage: copper [--hidden]           open Copper (or raise it); --hidden starts in the tray
       copper toggle               show Copper, or hide it when it has the focus
       copper close                what the window's ✕ does: hide the window (Copper stays in the
                                 bar), or quit when settings say so
       copper close-quits on|off   the ✕ quits Copper (on) or hides the window (off, the default)
       copper theme [desktop|<name>]
                                 the colours: the desktop's theme, or one of Copper's; alone,
                                 lists them (* the one in use)
       copper theme import <file>  use a theme file with the keys of Omarchy's colors.toml
       copper accent <#rrggbb>|theme
                                 another accent for the theme, or its own
       copper font copper|terminal
       copper text-size small|normal|large
       copper quick --json         the bar widget's contacts and quick messages, as JSON
       copper send <to> <text…>    send a message (to: a conversation, a name or an ID)
       copper send-quick <to> <n>  send quick message n (1-9)
       copper chat <to> [n]        the last n messages (default 20), as JSON; marks them read
       copper call <to> [--video]  call a conversation
       copper share <to> [--source screen:<output>|window:<address>|focused]
                                 share the desktop (in the running call, else without a
                                 call); without --source Copper asks what to share
       copper watch <to>           watch the desktop <to> offers you
       copper send-file <to> [path]
                                 send a file (without a path, Copper asks for one)
       copper open <to>            show a conversation in Copper
       copper watch-together <to> <url>
                                 watch a video together (each side plays it in mpv)
       copper turtle --list | <example>|<program.json> [--size N] [--out file.png]
                                 run a Turtle! program (the drawing tool's blocks, as JSON)
                                 and save what it draws; --list names the examples
       copper avatar <file>|--remove
                                 set your profile picture (cropped square), or remove it
       copper link                 on a new Copper: join your account from another device;
                                 prints the code to give that device
       copper link-device <code>   send your account to the new device showing <code>
       copper device-code          show a code here for a new phone or computer to scan; it
                                 gets your account (good once, for 2 minutes)
       copper accounts             this machine's accounts (* the open one)
       copper devices [--json]     this account's devices (this one, new ones to keep or
                                 revoke in Copper's Devices tab)
       copper devices keep <dev>   keep a new device (one restored from the backup or
                                 linked elsewhere)
       copper account <name>       open another account (a name, username or ID)
       copper add <id>             send a contact request to a Jami ID
       copper requests             contact requests waiting
       copper accept|decline <name|id>
                                 answer a contact request
       copper block <to>         block a contact: no messages, calls or requests from them
       copper unblock <to>         unblock a contact
       copper drawing pen <1-8>    the open drawing's pen width, in cells
       copper drawing save [file]  save the open drawing as a PNG (without a file: the save dialog)
       copper draw laser|pen|off|clear|shot
                                 on the screen you share: point, draw, wipe, screenshot
       copper connections [<to>] [--json]
                                 the devices this account is connected to and the path
                                 each connection takes (relayed, Tailscale, local, direct)
       copper sync status [--json] folder sync with your other devices: folders, devices,
                                 and the path each device is reached by
       copper sync on|off          start or stop Copper's own Syncthing for this account
       copper sync add <path> [label]
                                 share a folder with all your devices
       copper sync remove <folder> stop syncing a folder (its files stay)
       copper sync share <folder|path> <contact|conversation>
                                 offer a folder to a contact or a conversation's members
                                 (they read it; the owner writes)
       copper sync offers [--json] folders offered to you
       copper sync restored [yes|no]
                                 after a restore: the folders your backup kept, set them
                                 up again or not
       copper files [--json]       synced folders: yours, shared, conversations', offered
       copper files ls <folder> [path] [--json]
                                 a folder's files (folder: its name, id or conversation)
       copper files show <folder>  show a folder in Copper's files view
       copper files open <file>    open a file with the system's app
       copper files chat <to> [kind] [--json]
                                 a conversation's files, sent in it or in its members'
                                 synced folders (kind: images, gifs, audio,
                                 audio/messages, video, video/messages, documents)
       copper files folder <to> <name> [owner|everyone]
                                 add a folder next to a conversation's Chat, shared with
                                 its members: only you edit it (owner, the default) or
                                 everyone does
       copper files put <to> <folder[/sub]> <file…>
                                 add files or folders to a folder of the conversation (one
                                 you edit); the chat says so, in one line
       copper files add <to> <file>
                                 put a file in your synced folder of a conversation,
                                 without a message (needs sync on)
       copper card <to> [--title T] [--link URL]… [--text T]
                                 post a card in a chat: reactions and comments make it a
                                 thread; several links make a story
       copper agent [list] [--json]   your agents on this device, with their tasks
       copper agent new <name> [--about T] [--provider P] [--model M] [--instructions T]
       copper agent set <agent> name|description|instructions <text>
       copper agent set <agent> provider <provider> [model]
       copper agent pause|resume|delete <agent>
       copper agent task <agent> add <when> <what>
                                 when: \"daily 07:00\", \"mon,thu 09:00\",
                                 \"once 2027-01-28 09:00\"
       copper agent task <agent> run|remove <task>
       copper provider [list] [--json]   this device's AI providers
       copper provider add <address> [model]
                                 a local server that speaks OpenAI's chat API
       copper provider test|remove <provider>
       copper feed start <topic>   start your feed with a topic
       copper feed plan [now] [--json]   the editor's plan for today
       copper feed send <what>     send a reporter after something
       copper feed cancel <id> | show <id or address>
                                 an assignment; show what was left out
       copper feed interests [--json] | keep <interest> | forget <interest>
       copper feed wishes <text> | a-day <0-6>
       copper feed book <story> | timeline <story> | chapter <book> <title>
       copper feed [--json]        the feed's channels (yours and followed), on or off
       copper feed setup           set up @copper, the agent that runs your channels
       copper feed posts [channel] [-n N] [--json]
                                 the newest posts (all channels that are on, or one)
       copper feed say <text>      write to @copper about channels (\"new channel\", \"run all now\", …)
       copper feed ask [--in <card>] <text>
                                 ask @copper in its live chat (or in a card's comments)
       copper feed run <channel|all>
                                 run a channel now
       copper feed on|off <channel>
       copper feed comment <post-id> <text>
                                 comment on a post (write @copper to ask it)
       copper feed react <post-id> <emoji>
       copper feed usage [--json]  model calls and their cost, today and over 7 days
       copper feed model <scout|writer|chat|research> <haiku|sonnet|opus>
       copper feed invite <channel> <contact>
                                 let a contact follow one of your channels
       copper feed stories [--json]
                                 the stories: followed topics, research, channels' stories
       copper feed story <id|title> [--json]
                                 a story's timeline (★ new, ◷ found late, ✎ corrected)
       copper feed research <question>
                                 @copper researches it into a story (opus by default)
       copper feed follow <topic>  a story @copper keeps up to date every week
       copper feed archive|unarchive|delete|refresh story <story>
       copper feed merge <story> into <story>
       copper feed every <story> <week|month|off>
                                 how often @copper looks again on its own
       copper feed not-for-me <post-id>
                                 put a post away (👎, teaches the channel); copper feed undo
       copper feed outdated <post-id>
                                 mark a post without a date as outdated
       copper feed undated [--json]
                                 undated posts so far, and how many were outdated
       copper feed deck [--json]   what Catch up shows next
       copper transcribe <to> [n]  transcribe the newest (or nth newest) voice or video
                                 message of a conversation now
       copper transcription [self|all|off|send|nosend] [--json]
                                 this device's role: transcribes for itself, for all your
                                 devices, or not; send transcripts with your voice messages
       copper sync join <folder> [path] | decline <folder> | leave <folder>
       copper sync write <folder> <contact|all> on|off
                                 let a member (or every member) add and change files
       copper sync admin <folder> <contact> on|off
                                 the owner names admins, who choose who writes
       copper sync device <folder> <device> on|off
                                 a folder on or off for one of your devices
       copper backup [ACCT…|--all] [--file PATH]
                                 back up accounts, encrypted with a password Copper asks
                                 for in its window, to github.com/<you>/copper-backup
                                 (private, through gh) or to a file
       copper backup list          what the backup repo holds
       copper restore [ACCT…] [--file PATH]
                                 restore accounts from the repo or a file
       copper github status        the GitHub login and the backup repo
       copper github signin        sign in with Copper's GitHub App (the code shows in the window)
       copper backup auto [on|off] automatic daily backups (the password kept in the keyring)
       copper github publish [label] | unpublish
                                 show contacts a ✓ GitHub badge on the open account (it is
                                 listed in your public gist copper.json), or stop
       copper github find <login> [--json]
                                 the Copper accounts a GitHub user lists
       copper github add <login> [label]
                                 add a GitHub user's Copper account as a contact
       copper quit                 quit Copper (closing the window keeps it running)
       copper probe [--bench [--display-gpu]]
                                 the GPUs and codecs the desktop share can use
       copper --version";

fn cli(args: &[String]) -> Option<i32> {
    let req = match args.first().map(String::as_str) {
        None => return None,
        Some("--version" | "-V") => {
            println!("copper {}", env!("CARGO_PKG_VERSION"));
            return Some(0);
        }
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Some(0);
        }
        Some("turtle") => return Some(turtle_cli(&args[1..])),
        Some("probe") => {
            let has = |f: &str| args[1..].iter().any(|a| a == f);
            return Some(probe(has("--bench"), has("--display-gpu")));
        }
        Some("quick") if args.get(1).map(String::as_str) == Some("--json") => Request::Quick,
        Some("show") => Request::Show,
        Some("draw") if args.len() == 2 => Request::Draw { what: args[1].clone() },
        Some("ui") if args.len() == 2 => Request::Ui { what: args[1].clone() },
        Some("toggle") => Request::Toggle,
        // What the window's ✕ does: hide it, or quit when settings say so.
        Some("close") if args.len() == 1 => Request::Ui { what: "window-close".into() },
        // The open drawing: the pen's width, and saving it (a path, else the save dialog).
        Some("drawing") if args.len() == 3 && args[1] == "pen" => Request::Ui { what: format!("draw-pen:{}", args[2]) },
        Some("drawing") if args.len() == 2 && args[1] == "save" => Request::Ui { what: "draw-save".into() },
        Some("drawing") if args.len() == 3 && args[1] == "save" => {
            let p = std::path::Path::new(&args[2]);
            let p = if p.is_absolute() { p.to_path_buf() } else { std::env::current_dir().unwrap_or_default().join(p) };
            Request::Ui { what: format!("draw-save:{}", p.display()) }
        }
        Some("theme") if args.len() == 3 && args[1] == "import" => {
            let file = std::fs::canonicalize(&args[2]).map_or_else(|_| args[2].clone(), |c| c.to_string_lossy().into_owned());
            Request::Ui { what: format!("look:theme:import {file}") }
        }
        Some("theme") if args.len() <= 2 => Request::Ui { what: format!("look:theme:{}", args.get(1).map_or("", String::as_str)) },
        Some(w @ ("accent" | "font" | "text-size")) if args.len() == 2 => Request::Ui { what: format!("look:{w}:{}", args[1]) },
        Some("close-quits") if matches!(args.get(1).map(String::as_str), Some("on" | "off")) && args.len() == 2 => Request::Ui { what: format!("close-quits:{}", args[1]) },
        Some("github") if matches!(args.get(1).map(String::as_str), Some("publish" | "unpublish" | "find" | "add")) => {
            let what = args[1].clone();
            let rest: Vec<String> = args[2..].iter().filter(|a| *a != "--json").cloned().collect();
            let json = args.iter().any(|a| a == "--json");
            match what.as_str() {
                "publish" => Request::Github { what, arg: None, label: rest.first().cloned(), json },
                "unpublish" => Request::Github { what, arg: None, label: None, json },
                _ if rest.is_empty() => {
                    eprintln!("copper github {what} <login>");
                    return Some(2);
                }
                _ => Request::Github { what, arg: rest.first().cloned(), label: rest.get(1).cloned(), json },
            }
        }
        Some("backup") if args.get(1).map(String::as_str) == Some("list") => Request::BackupList,
        Some("backup") if args.get(1).map(String::as_str) == Some("auto") => match args.get(2).map(String::as_str) {
            Some(w @ ("on" | "off")) => Request::Github { what: "auto".into(), arg: Some(w.into()), label: None, json: false },
            None | Some("--json") => Request::Github { what: "auto".into(), arg: None, label: None, json: args.iter().any(|a| a == "--json") },
            _ => {
                eprintln!("copper backup auto [on|off] [--json]");
                return Some(2);
            }
        },
        Some("github") if args.get(1).map(String::as_str) == Some("signin") => Request::Github { what: "signin".into(), arg: None, label: None, json: false },
        Some(c @ ("backup" | "restore")) => {
            let (mut accounts, mut all, mut file) = (Vec::new(), false, None);
            let mut it = args[1..].iter();
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--all" => all = true,
                    "--file" => match it.next() {
                        Some(p) => file = Some(std::path::absolute(p).map_or_else(|_| p.clone(), |c| c.to_string_lossy().into_owned())),
                        None => {
                            eprintln!("{USAGE}");
                            return Some(2);
                        }
                    },
                    _ => accounts.push(a.clone()),
                }
            }
            if c == "backup" {
                Request::Backup { accounts, all, file }
            } else {
                Request::Restore { accounts, file }
            }
        }
        Some("github") if args.get(1).map(String::as_str) == Some("status") => Request::GithubStatus,
        Some("sync") => match (args.get(1).map(String::as_str), args.len()) {
            (Some("status") | None, _) => Request::Sync { what: "status".into(), arg: None, label: None, json: args.iter().any(|a| a == "--json") },
            (Some(w @ ("on" | "off")), 2) => Request::Sync { what: w.into(), arg: None, label: None, json: false },
            (Some("add"), 3 | 4) => Request::Sync {
                what: "add".into(),
                arg: Some(std::fs::canonicalize(&args[2]).map_or_else(|_| args[2].clone(), |c| c.to_string_lossy().into_owned())),
                label: args.get(3).cloned(),
                json: false,
            },
            (Some("remove"), 3) => Request::Sync { what: "remove".into(), arg: Some(args[2].clone()), label: None, json: false },
            (Some("share"), 4) => Request::Sync {
                what: "share".into(),
                arg: Some(std::fs::canonicalize(&args[2]).map_or_else(|_| args[2].clone(), |c| c.to_string_lossy().into_owned())),
                label: Some(args[3].clone()),
                json: false,
            },
            (Some("restored"), 2 | 3) => Request::Sync { what: "restored".into(), arg: args.get(2).cloned(), label: None, json: false },
            (Some("offers"), _) => Request::Sync { what: "offers".into(), arg: None, label: None, json: args.iter().any(|a| a == "--json") },
            (Some("join"), 3 | 4) => Request::Sync {
                what: "join".into(),
                arg: Some(args[2].clone()),
                label: args.get(3).map(|p| std::path::absolute(p).map_or_else(|_| p.clone(), |c| c.to_string_lossy().into_owned())),
                json: false,
            },
            (Some(w @ ("decline" | "leave")), 3) => Request::Sync { what: w.into(), arg: Some(args[2].clone()), label: None, json: false },
            (Some(w @ ("write" | "admin" | "device")), 5) => Request::Sync { what: w.into(), arg: Some(args[2].clone()), label: Some(format!("{} {}", args[3], args[4])), json: false },
            _ => {
                eprintln!("{USAGE}");
                return Some(2);
            }
        },
        Some("connections") if args.len() <= 3 => {
            let rest: Vec<&String> = args[1..].iter().filter(|a| *a != "--json").collect();
            if rest.len() > 1 {
                eprintln!("{USAGE}");
                return Some(2);
            }
            Request::Connections { to: rest.first().map(|s| s.to_string()), json: args.iter().any(|a| a == "--json") }
        }
        Some("quit") => Request::Quit,
        Some("chat") if args.len() >= 2 => Request::Chat { to: args[1].clone(), limit: args.get(2).and_then(|n| n.parse().ok()).unwrap_or(20) },
        Some("call") if args.len() >= 2 => Request::Call { to: args[1].clone(), video: args[2..].iter().any(|a| a == "--video") },
        Some("share") if args.len() == 2 || (args.len() == 4 && args[2] == "--source") => {
            Request::ShareScreen { to: args[1].clone(), source: args.get(3).cloned() }
        }
        Some("send-file") if args.len() >= 2 => Request::SendFile {
            to: args[1].clone(),
            // The running Copper has its own working directory.
            path: args.get(2).map(|p| std::fs::canonicalize(p).map_or_else(|_| p.clone(), |c| c.to_string_lossy().into_owned())),
        },
        Some("watch") if args.len() == 2 => Request::Watch { to: args[1].clone() },
        Some("open") if args.len() == 2 => Request::Open { to: args[1].clone() },
        Some("link") if args.len() == 1 => Request::Link,
        Some("watch-together") if args.len() == 3 => Request::WatchTogether { to: args[1].clone(), url: args[2].clone() },
        Some("avatar") if args.len() == 2 => Request::Avatar {
            path: (args[1] != "--remove").then(|| std::fs::canonicalize(&args[1]).map_or_else(|_| args[1].clone(), |c| c.to_string_lossy().into_owned())),
        },
        Some("accounts") if args.len() == 1 => Request::Accounts,
        Some("devices") if args.len() == 1 || (args.len() == 2 && args[1] == "--json") => {
            Request::Devices { what: "list".into(), arg: None, json: args.len() == 2 }
        }
        Some("devices") if args.len() == 3 && args[1] == "keep" => Request::Devices { what: "keep".into(), arg: Some(args[2].clone()), json: false },
        Some("account") if args.len() == 2 => Request::UseAccount { to: args[1].clone() },
        Some("transcribe") if (2..=3).contains(&args.len()) => {
            Request::Transcription { what: "transcribe".into(), arg: Some(args[1].clone()), n: args.get(2).and_then(|n| n.parse().ok()).unwrap_or(1), json: false }
        }
        Some("transcription") => {
            let json = args.iter().any(|a| a == "--json");
            match args.get(1).map(String::as_str).filter(|a| *a != "--json") {
                None => Request::Transcription { what: "role".into(), arg: None, n: 0, json },
                Some(r @ ("self" | "all" | "off" | "send" | "nosend")) => Request::Transcription { what: "role".into(), arg: Some(r.into()), n: 0, json },
                _ => {
                    eprintln!("copper transcription [self|all|off|send|nosend] [--json]");
                    return Some(2);
                }
            }
        }
        Some("card") if args.len() >= 3 => {
            let mut v = serde_json::json!({"title": "", "links": "", "text": ""});
            let mut i = 2;
            while i < args.len() {
                match (args[i].as_str(), args.get(i + 1)) {
                    ("--link", Some(x)) => v["links"] = format!("{} {x}", v["links"].as_str().unwrap_or("")).trim().into(),
                    ("--text", Some(x)) => v["text"] = x.clone().into(),
                    ("--title", Some(x)) => v["title"] = x.clone().into(),
                    _ => {
                        eprintln!("{USAGE}");
                        return Some(2);
                    }
                }
                i += 2;
            }
            Request::Feed { what: "card".into(), arg: Some(args[1].clone()), text: Some(v.to_string()), json: false }
        }
        Some("feed") => {
            let json = args.iter().any(|a| a == "--json");
            let rest: Vec<String> = args[1..].iter().filter(|a| *a != "--json").cloned().collect();
            let joined = |from: usize| (rest.len() > from).then(|| rest[from..].join(" "));
            match rest.first().map(String::as_str) {
                None | Some("channels") => Request::Feed { what: "channels".into(), arg: None, text: None, json },
                Some("setup") => Request::Feed { what: "setup".into(), arg: None, text: None, json },
                Some("usage") => Request::Feed { what: "usage".into(), arg: None, text: None, json },
                Some("posts") => {
                    let mut n = None;
                    let mut ch = vec![];
                    let mut i = 1;
                    while i < rest.len() {
                        if rest[i] == "-n" {
                            n = rest.get(i + 1).cloned();
                            i += 2;
                        } else {
                            ch.push(rest[i].clone());
                            i += 1;
                        }
                    }
                    Request::Feed { what: "posts".into(), arg: (!ch.is_empty()).then(|| ch.join(" ")), text: n, json }
                }
                Some("say") if rest.len() >= 2 => Request::Feed { what: "say".into(), arg: None, text: joined(1), json },
                Some("ask") if rest.len() >= 4 && rest[1] == "--in" => Request::Feed { what: "ask".into(), arg: Some(rest[2].clone()), text: joined(3), json },
                Some("ask") if rest.len() >= 2 => Request::Feed { what: "ask".into(), arg: None, text: joined(1), json },
                Some(w @ ("run" | "on" | "off")) if rest.len() >= 2 => Request::Feed { what: w.into(), arg: joined(1), text: None, json },
                Some(w @ ("comment" | "react")) if rest.len() >= 3 => Request::Feed { what: w.into(), arg: Some(rest[1].clone()), text: joined(2), json },
                Some("model") if rest.len() == 3 => Request::Feed { what: "model".into(), arg: Some(rest[1].clone()), text: Some(rest[2].clone()), json },
                Some("invite") if rest.len() == 3 => Request::Feed { what: "invite".into(), arg: Some(rest[1].clone()), text: Some(rest[2].clone()), json },
                Some(w @ ("stories" | "undated" | "deck" | "undo")) if rest.len() == 1 => Request::Feed { what: w.into(), arg: None, text: None, json },
                Some("story") if rest.len() >= 2 => Request::Feed { what: "story".into(), arg: joined(1), text: None, json },
                Some(w @ ("research" | "follow")) if rest.len() >= 2 => Request::Feed { what: w.into(), arg: None, text: joined(1), json },
                Some(w @ ("not-for-me" | "outdated")) if rest.len() == 2 => Request::Feed { what: w.into(), arg: Some(rest[1].clone()), text: None, json },
                Some(w @ ("archive" | "unarchive" | "delete" | "refresh")) if rest.len() >= 3 && rest[1] == "story" => Request::Feed { what: format!("story-{w}"), arg: joined(2), text: None, json },
                Some("merge") if rest.len() >= 4 && rest.contains(&"into".to_owned()) => {
                    let at = rest.iter().position(|a| a == "into").unwrap_or(0);
                    Request::Feed { what: "story-merge".into(), arg: Some(rest[1..at].join(" ")), text: Some(rest[at + 1..].join(" ")), json }
                }
                Some("plan") if rest.len() == 1 => Request::Feed { what: "plan".into(), arg: None, text: None, json },
                Some("plan") if rest.len() == 2 && rest[1] == "now" => Request::Feed { what: "plan-now".into(), arg: None, text: None, json },
                Some("interests") if rest.len() == 1 => Request::Feed { what: "interests".into(), arg: None, text: None, json },
                Some(w @ ("start" | "send" | "cancel" | "show" | "wishes" | "keep" | "forget" | "a-day" | "book" | "timeline")) if rest.len() >= 2 => Request::Feed { what: w.into(), arg: joined(1), text: None, json },
                Some("chapter") if rest.len() >= 3 => Request::Feed { what: "chapter".into(), arg: Some(rest[1].clone()), text: joined(2), json },
                Some("every") if rest.len() >= 3 => Request::Feed { what: "story-every".into(), arg: Some(rest[1..rest.len() - 1].join(" ")), text: rest.last().cloned(), json },
                _ => {
                    eprintln!("{USAGE}");
                    return Some(2);
                }
            }
        }
        Some("files") => {
            let json = args.iter().any(|a| a == "--json");
            let rest: Vec<String> = args[1..].iter().filter(|a| *a != "--json").cloned().collect();
            match rest.first().map(String::as_str) {
                None => Request::Files { what: "list".into(), arg: None, path: None, json },
                Some("ls") if rest.len() >= 2 => Request::Files { what: "ls".into(), arg: Some(rest[1].clone()), path: rest.get(2).cloned(), json },
                Some("show") if rest.len() == 2 => Request::Files { what: "show".into(), arg: Some(rest[1].clone()), path: None, json },
                Some("chat") if (2..=3).contains(&rest.len()) => Request::Files { what: "chat".into(), arg: Some(rest[1].clone()), path: rest.get(2).cloned(), json },
                Some("add") if rest.len() == 3 => Request::Files {
                    what: "add".into(),
                    arg: Some(rest[1].clone()),
                    path: Some(std::fs::canonicalize(&rest[2]).map_or_else(|_| rest[2].clone(), |c| c.to_string_lossy().into_owned())),
                    json,
                },
                Some("folder") if (3..=4).contains(&rest.len()) => Request::Files {
                    what: "folder".into(),
                    arg: Some(rest[1].clone()),
                    path: Some(format!("{}:{}", rest.get(3).map_or("owner", String::as_str), rest[2])),
                    json,
                },
                Some("put") if rest.len() >= 4 => Request::Files {
                    what: "put".into(),
                    arg: Some(rest[1].clone()),
                    path: Some(
                        std::iter::once(rest[2].clone())
                            .chain(rest[3..].iter().map(|f| std::fs::canonicalize(f).map_or_else(|_| f.clone(), |c| c.to_string_lossy().into_owned())))
                            .collect::<Vec<_>>()
                            .join("\u{1f}"),
                    ),
                    json,
                },
                Some("open") if rest.len() == 2 => Request::Files {
                    what: "open".into(),
                    arg: Some(std::fs::canonicalize(&rest[1]).map_or_else(|_| rest[1].clone(), |c| c.to_string_lossy().into_owned())),
                    path: None,
                    json,
                },
                _ => {
                    eprintln!("copper files [--json] | ls <folder> [path] [--json] | show <folder> | open <file> | chat <to> [kind] [--json] | add <to> <file> | folder <to> <name> [owner|everyone] | put <to> <folder[/sub]> <file…>");
                    return Some(2);
                }
            }
        }
        Some("add") if args.len() == 2 => Request::Contact { what: "add".into(), arg: Some(args[1].clone()) },
        Some("requests") if args.len() == 1 => Request::Contact { what: "requests".into(), arg: None },
        Some(w @ ("accept" | "decline")) if args.len() == 2 => Request::Contact { what: w.into(), arg: Some(args[1].clone()) },
        Some("device-code") if args.len() == 1 => Request::DeviceCode,
        Some("agent") => {
            let json = args.iter().any(|a| a == "--json");
            let mut rest: Vec<String> = args[1..].iter().filter(|a| *a != "--json").cloned().collect();
            if rest.is_empty() {
                rest.push("list".into());
            }
            Request::Agent { args: rest, json }
        }
        Some("provider") => return Some(agents_ui::provider_command(&args[1..])),
        Some("link-device") if args.len() == 2 => Request::LinkDevice { token: args[1].clone() },
        Some(b @ ("block" | "unblock")) if args.len() == 2 => Request::Block { to: args[1].clone(), block: b == "block" },
        Some("send") if args.len() >= 3 => Request::Send { to: args[1].clone(), text: args[2..].join(" ") },
        Some("send-quick") if args.len() == 3 => match args[2].parse::<usize>() {
            Ok(n) if n >= 1 => Request::SendQuick { to: args[1].clone(), index: n - 1 },
            _ => {
                eprintln!("copper: quick messages are numbered from 1");
                return Some(2);
            }
        },
        Some(_) => {
            eprintln!("{USAGE}");
            return Some(2);
        }
    };
    let json = matches!(req, Request::Quick);
    match request(&req) {
        Ok(Reply::Quick(state)) if json => {
            println!("{}", serde_json::to_string(&state).unwrap_or_default());
            Some(0)
        }
        Ok(Reply::Chat(chat)) => {
            println!("{}", serde_json::to_string(&chat).unwrap_or_default());
            Some(0)
        }
        Ok(Reply::Text { text }) => {
            println!("{text}");
            Some(0)
        }
        Ok(Reply::Error { message }) => {
            eprintln!("copper: {message}");
            Some(1)
        }
        Ok(_) => Some(0),
        Err(e) => {
            if json {
                // The bar plugin reads this to show Copper as not running.
                println!("{{\"running\":false}}");
                return Some(0);
            }
            eprintln!("copper: {e}");
            Some(1)
        }
    }
}

/// Point the XDG dirs at a separate profile, before anything reads them.
fn use_profile() {
    if let Some(dir) = std::env::var_os("COPPER_PROFILE").map(std::path::PathBuf::from) {
        for (var, sub) in [("XDG_DATA_HOME", "data"), ("XDG_CONFIG_HOME", "config"), ("XDG_CACHE_HOME", "cache")] {
            let p = dir.join(sub);
            let _ = std::fs::create_dir_all(&p);
            // SAFETY: single-threaded here, before any other thread starts.
            unsafe { std::env::set_var(var, p) };
        }
    }
}

/// Print what each GPU offers the desktop share, the tiers Copper would pick, and with
/// `--bench` how fast each tier encodes and decodes a desktop-sized stream. The benchmark
/// leaves the GPU that drives the screen alone unless `--display-gpu` is given: a codec
/// that hangs resets its GPU, and the desktop with it.
fn probe(bench: bool, display_gpu: bool) -> i32 {
    use copper_desk::gpu;
    let _ = tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::new("error")).try_init();
    for r in gpu::report() {
        println!("{}{}", r.node.display(), if r.compositor { "  (the compositor's GPU)" } else { "" });
        match &r.vulkan {
            Ok(v) => println!("  gliff GPU pipeline: yes, {v}"),
            Err(e) => println!("  gliff GPU pipeline: no ({e})"),
        }
        match &r.va {
            Ok(v) => println!("  VA-API: {v}; H.264 encode {}, decode {}", yes(r.va_encode), yes(r.va_decode)),
            Err(e) => println!("  VA-API: no ({e})"),
        }
    }
    let at = |t: &gpu::Tier| t.node().map(|n| format!(" on {}", n.display())).unwrap_or_default();
    let (e, d) = (gpu::encode_tier(), gpu::decode_tier());
    println!("sharing uses: {}{}", e.label(), at(&e));
    println!("watching uses: {}{}", d.label(), at(&d));
    if !bench {
        return 0;
    }
    let (w, h) = copper_desk::share::focused_screen().map(|s| (s.width, s.height)).unwrap_or((1920, 1080));
    println!("benchmark: {w}x{h}, 120 changing frames");
    for (name, r) in gpu::bench(w, h, 120, display_gpu) {
        match r {
            Ok(b) => println!(
                "  {name:<36} encode {:6.1} ms ({:5.0} fps)  decode {:6.1} ms  {:6.1} KiB/frame",
                b.encode_ms, 1000.0 / b.encode_ms.max(0.001), b.decode_ms, b.kbytes_per_frame
            ),
            Err(e) => println!("  {name:<36} failed: {e:#}"),
        }
    }
    0
}

fn yes(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

fn main() {
    use_profile();
    tracing_subscriber::fmt()
        .with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "warn,copper=info,copper_desk=info".into()))
        .with_writer(std::io::stderr)
        .init();
    setup::migrate_from_joma();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let hidden = args.iter().any(|a| a == "--hidden") || std::env::var_os("COPPER_HIDDEN").is_some();
    args.retain(|a| a != "--hidden");
    if let Some(code) = cli(&args) {
        std::process::exit(code);
    }
    // One Copper at a time: raise the running one (at login, leave it be).
    if request(&if hidden { Request::Quick } else { Request::Show }).is_ok() {
        return;
    }
    // Started from a shell without a desktop (over SSH, a TTY): say how to start it.
    if std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("DISPLAY").is_none() {
        eprintln!(
            "copper: no desktop in this shell (over SSH?). Start Copper from the desktop, or through \
             your session: systemd-run --user --unit=copper {}",
            setup::exe().display()
        );
        std::process::exit(1);
    }
    // Jami writes some files of a device link into the current directory: keep them in
    // Copper's cache instead of wherever Copper was started.
    if let Some(cache) = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache")))
    {
        let dir = cache.join("copper");
        if std::fs::create_dir_all(&dir).is_ok() {
            let _ = std::env::set_current_dir(dir);
        }
    }
    setup::refresh();
    let hidden = hidden && hypr::start_hidden();
    hypr::START_HIDDEN.store(hidden, std::sync::atomic::Ordering::SeqCst);
    // Started in the tray, the window opens as the panel; else as a full window.
    hypr::set_shape(if hidden { hypr::Shape::Compact } else { hypr::Shape::Full });
    if !hidden {
        hypr::float_at_start();
    }
    let (tx, rx) = futures::channel::mpsc::unbounded::<AppMsg>();
    let ipc_tx = tx.clone();
    if let Err(e) = ipc::serve(move |p| {
        let _ = ipc_tx.unbounded_send(AppMsg::Ipc(p));
    }) {
        eprintln!("copper: {e}");
    }
    Application::new().with_assets(ui::Assets).run(move |cx: &mut App| {
        if let Err(e) = cx.text_system().add_fonts(theme::FONTS.iter().map(|f| std::borrow::Cow::Borrowed(*f)).collect()) {
            tracing::warn!("Copper's fonts did not load: {e}");
        }
        cx.bind_keys([
            KeyBinding::new("ctrl-q", Quit, None),
            KeyBinding::new("f1", ShowKeys, None),
            KeyBinding::new("ctrl-/", ShowKeys, None),
            KeyBinding::new("alt-j", NextConversation, None),
            KeyBinding::new("alt-k", PrevConversation, None),
            KeyBinding::new("alt-down", NextConversation, None),
            KeyBinding::new("alt-up", PrevConversation, None),
            KeyBinding::new("ctrl-tab", NextConversation, None),
            KeyBinding::new("ctrl-shift-tab", PrevConversation, None),
            KeyBinding::new("ctrl-n", NewConversation, None),
            KeyBinding::new("ctrl-k", Search, None),
            KeyBinding::new("ctrl-f", Search, None),
            KeyBinding::new("escape", Cancel, None),
            KeyBinding::new("ctrl-shift-c", CallAudio, None),
            KeyBinding::new("ctrl-shift-v", CallVideo, None),
            KeyBinding::new("ctrl-shift-a", AcceptCall, None),
            KeyBinding::new("ctrl-shift-e", HangUp, None),
            KeyBinding::new("ctrl-shift-m", ToggleMute, None),
            KeyBinding::new("ctrl-shift-o", ToggleCamera, None),
            KeyBinding::new("ctrl-shift-s", ShareDesktop, None),
            KeyBinding::new("ctrl-shift-f", ToggleFavorite, None),
            KeyBinding::new("ctrl-shift-k", ToggleContacts, None),
            KeyBinding::new("f11", ToggleFullscreen, None),
            KeyBinding::new("ctrl-shift-enter", FocusStage, None),
            KeyBinding::new("ctrl-=", ZoomIn, None),
            KeyBinding::new("ctrl-+", ZoomIn, None),
            KeyBinding::new("ctrl--", ZoomOut, None),
            KeyBinding::new("ctrl-0", ZoomFit, None),
            KeyBinding::new("ctrl-1", TabChats, None),
            KeyBinding::new("ctrl-2", TabFeed, None),
            KeyBinding::new("ctrl-3", TabContacts, None),
            KeyBinding::new("ctrl-4", TabFiles, None),
            KeyBinding::new("ctrl-5", TabSettings, None),
            KeyBinding::new("ctrl-6", TabAccounts, None),
            KeyBinding::new("ctrl-7", TabDevices, None),
            KeyBinding::new("ctrl-8", TabAgents, None),
            KeyBinding::new("ctrl-enter", AcceptRequest, None),
            KeyBinding::new("ctrl-backspace", DeclineRequest, None),
            KeyBinding::new("ctrl-.", ToggleQuick, None),
            KeyBinding::new("alt-1", Quick1, None),
            KeyBinding::new("alt-2", Quick2, None),
            KeyBinding::new("alt-3", Quick3, None),
            KeyBinding::new("alt-4", Quick4, None),
            KeyBinding::new("alt-5", Quick5, None),
            KeyBinding::new("alt-6", Quick6, None),
            KeyBinding::new("alt-7", Quick7, None),
            KeyBinding::new("alt-8", Quick8, None),
            KeyBinding::new("alt-9", Quick9, None),
        ]);
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions { title: Some(if hidden { hypr::HIDDEN_TITLE } else { "Copper" }.into()), ..Default::default() }),
            app_id: Some("copper".into()),
            ..Default::default()
        };
        let mut rx = Some(rx);
        let tx = tx.clone();
        cx.open_window(options, move |window, cx| {
            let rx = rx.take().expect("one window");
            // GPUI's Wayland window maps without the title of its options: set it now, so
            // Hyprland's rules on the first title (see `hypr`) see it.
            window.set_window_title(if hidden { hypr::HIDDEN_TITLE } else { "Copper" });
            // Closing hides the window and Copper keeps running (Ctrl+Q quits), unless
            // settings → about says the ✕ quits.
            window.on_window_should_close(cx, |window, cx| {
                if app::CLOSE_QUITS.load(std::sync::atomic::Ordering::Relaxed) {
                    window.dispatch_action(Box::new(Quit), cx);
                    return false;
                }
                !hypr::hide()
            });
            cx.new(|cx| Copper::new(tx.clone(), rx, window, cx))
        })
        .expect("failed to open the window");
        cx.activate(true);
    });
    copper_jami::stop();
}

/// `copper turtle`: run an example or a program file, save the picture as a PNG.
fn turtle_cli(args: &[String]) -> i32 {
    if args.first().map(String::as_str) == Some("--list") {
        for (name, what, size, _) in turtle::examples() {
            println!("{name:18} {size:>3}×{size:<3} {what}");
        }
        return 0;
    }
    let (mut src, mut size, mut out) = (None, None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--size" => size = it.next().and_then(|v| v.parse::<usize>().ok()),
            "--out" => out = it.next().cloned(),
            _ => src = Some(a.clone()),
        }
    }
    let Some(src) = src else {
        eprintln!("{USAGE}");
        return 2;
    };
    let (prog, default_size) = match turtle::examples().into_iter().find(|e| e.0 == src) {
        Some((_, _, n, prog)) => (prog, n),
        None => match std::fs::read_to_string(&src).map_err(|e| e.to_string()).and_then(|t| serde_json::from_str::<Vec<turtle::Block>>(&t).map_err(|e| e.to_string())) {
            Ok(prog) => (prog, 64),
            Err(e) => {
                eprintln!("copper: {src}: not an example or a program file ({e})");
                return 1;
            }
        },
    };
    let n = size.unwrap_or(default_size).clamp(avatar::GRID_MIN, avatar::GRID_MAX);
    let run = turtle::run(&prog, n, 0xc0caf5);
    let mut art = avatar::PixelArt::new(n);
    for s in &run.segments {
        if let Some(c) = s.color {
            let cell = |(x, y): (f32, f32)| (x.floor() as i64, y.floor() as i64);
            art.line(cell(s.from), cell(s.to), 1, Some(c), false);
        }
    }
    let out = out.unwrap_or_else(|| format!("{}.png", src.trim_end_matches(".json").replace(' ', "-")));
    if let Err(e) = std::fs::write(&out, art.png(art.scale_for(1024))) {
        eprintln!("copper: {out}: {e}");
        return 1;
    }
    println!("{out} ({n}×{n}, {} moves)", run.segments.len());
    if let Some(e) = run.error {
        eprintln!("copper: the program stopped: {e}");
        return 1;
    }
    0
}
