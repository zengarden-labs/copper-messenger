#!/usr/bin/env bash
# Try this branch's Copper with your own account, without installing it.
#
#   scripts/try-dev.sh          build (release), close the installed Copper, open this one
#   scripts/try-dev.sh back     close this one, open the installed Copper again
#
# Both use the same Jami data, so only one is open at a time. Copper's own settings are
# copied first to ~/.config/copper-before-dev (once; the copy is not overwritten).
set -euo pipefail

repo="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
installed="$HOME/.local/bin/copper"
config="${XDG_CONFIG_HOME:-$HOME/.config}/copper"
target="$(cd "$repo" && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')"
dev="$target/release/copper"

close() {
  timeout 15 "$1" quit >/dev/null 2>&1 || true
  sleep 2
}

if [[ ${1:-} == back ]]; then
  close "$dev"
  setsid -f "$installed" >/dev/null 2>&1
  echo "the installed Copper is open again"
  exit 0
fi

(cd "$repo" && cargo build --release -p copper)
[[ -d $config && ! -e $config-before-dev ]] && cp -a "$config" "$config-before-dev"
[[ -x $installed ]] && close "$installed"
setsid -f "$dev" >/dev/null 2>&1
echo "the dev Copper is open; scripts/try-dev.sh back returns to the installed one"
