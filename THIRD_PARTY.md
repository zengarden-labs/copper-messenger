# Third-party code and licences

Copper is licensed under the GNU General Public License, version 3 or later
([LICENSE](LICENSE)). The GPL is required, not chosen freely: Copper links the Jami daemon
(libjami), which is GPL-3.0-or-later, and the Android app is built from Jami Android
(GPL-3.0-or-later).

| What | Licence | How Copper uses it |
|---|---|---|
| [Jami daemon](https://git.jami.net/savoirfairelinux/jami-daemon) (libjami), Savoir-faire Linux | GPL-3.0-or-later | linked at run time (Arch's `jami-daemon` package); not in this repository |
| [Jami Android](https://git.jami.net/savoirfairelinux/jami-client-android), Savoir-faire Linux | GPL-3.0-or-later | the Android build downloads its sources at a pinned revision and applies `android/overlay` and `android/patches`; not in this repository |
| [gliff](https://github.com/omacom/gliff), Kevin McConnell | MIT ([LICENSE-gliff](LICENSE-gliff)) | its crates as git dependencies (desktop share capture, protocol, transport); `crates/hypr-capture` and `crates/copper-desk/src/rate.rs` are copied from it, with the changes noted in those files |
| [GPUI](https://www.gpui.rs) (Zed Industries) | Apache-2.0 | the interface toolkit, a Cargo dependency |
| [Syncthing](https://syncthing.net) | MPL-2.0 | a separate program Copper starts for folder sync (Arch's `syncthing` package); not distributed with Copper |
| [mise](https://mise.jdx.dev) | MIT | installs and updates Copper releases; not distributed with Copper |
| [Omarchy](https://github.com/basecamp/omarchy) themes | MIT | `android/themes/*.toml`, the colours of Omarchy's themes, built into the desktop and the phone app |
| [Inter](https://github.com/rsms/inter) | OFL-1.1 | `assets/fonts/Inter-*.ttf`, the interface's font |
| [Space Grotesk](https://github.com/floriankarsten/space-grotesk) | OFL-1.1 | `assets/fonts/SpaceGrotesk-*.ttf`, titles |
| [JetBrains Mono](https://www.jetbrains.com/lp/mono/) | OFL-1.1 (`android/overlay/copper/JetBrainsMono-OFL.txt`) | the Android app's sizes and numbers in the files screen |
| [Google Sans Flex](https://github.com/googlefonts/googlesans-flex) | OFL-1.1 (`android/overlay/copper/GoogleSansFlex-OFL.txt`); "Google Sans" is a Google trademark | the phone apps' font (static instances; also `mobile/fonts/`) |
| [Bouncy Castle](https://www.bouncycastle.org) | Bouncy Castle Licence (MIT-style) | Argon2id in the Android app (restoring backups), a Gradle dependency |

Other Rust dependencies are listed in `Cargo.lock` with their licences in their crates.
