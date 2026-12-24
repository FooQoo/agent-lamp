#!/bin/sh
# Builds the release archives into release-out/ and pins them in the plugin.
set -eu
cd "$(dirname "$0")/.."
conf=plugins/agent-lamp/release.conf
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
repository=$(sed -n 's/^repository = "\(.*\)"$/\1/p' Cargo.toml)
for tool in claude codex; do
  manifest="plugins/agent-lamp/.$tool-plugin/plugin.json"
  grep -q "\"version\": \"$version\"" "$manifest" ||
    { echo "$manifest is not at version $version" >&2; exit 1; }
done
export MACOSX_DEPLOYMENT_TARGET=11.0
# Panic messages name source files; keep the folders of this computer out of them.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
export RUSTFLAGS="--remap-path-prefix=$cargo_home=/cargo --remap-path-prefix=$(rustc --print sysroot)=/rust --remap-path-prefix=$PWD=/agent-lamp"
rm -rf release-out && mkdir release-out
python3 scripts/notices.py > release-out/THIRD-PARTY-NOTICES.txt
sed -i '' -e "s/^version=.*/version=$version/" -e "s|^url=.*|url=$repository/releases/download/v$version|" "$conf"
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --target "$target"
  if grep -aqF "$HOME" "target/$target/release/agent-lamp"; then
    echo "the program for $target names your home folder" >&2; exit 1
  fi
  archive="release-out/agent-lamp-$version-$target.tar.gz"
  COPYFILE_DISABLE=1 tar -czf "$archive" --uid 0 --gid 0 --uname root --gname wheel \
    -C "target/$target/release" agent-lamp -C "$PWD" LICENSE -C "$PWD/release-out" THIRD-PARTY-NOTICES.txt
  sum=$(shasum -a 256 "$archive" | cut -d ' ' -f 1)
  sed -i '' "s/^\(sha256_$(echo "$target" | tr - _)\)=.*/\1=$sum/" "$conf"
done
ls -lh release-out
