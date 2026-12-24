#!/bin/sh
# Usage: raise-version.sh patch|minor|major. Raises the version everywhere and prints it.
set -eu
cd "$(dirname "$0")/.."
now=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
new=$(echo "$now" | awk -F. -v part="${1:-}" '
  part == "major" { print $1 + 1 ".0.0" }
  part == "minor" { print $1 "." $2 + 1 ".0" }
  part == "patch" { print $1 "." $2 "." $3 + 1 }')
[ -n "$new" ] || { echo "usage: $0 patch|minor|major" >&2; exit 1; }
perl -pi -e "s/^version = \"\Q$now\E\"\$/version = \"$new\"/" Cargo.toml
for tool in claude codex; do
  perl -pi -e "s/\"version\": \"\Q$now\E\"/\"version\": \"$new\"/" "plugins/agent-lamp/.$tool-plugin/plugin.json"
done
cargo update --workspace --quiet # brings Cargo.lock up to date, and no library
echo "$new"
