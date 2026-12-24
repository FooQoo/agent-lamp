#!/bin/sh
# Builds the release archives into release-out/ and pins them in the plugin.
set -eu
cd "$(dirname "$0")/.."
conf=plugins/agent-lamp/release.conf
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
for manifest in plugins/agent-lamp/.claude-plugin/plugin.json plugins/agent-lamp/.codex-plugin/plugin.json plugins/agent-lamp/.antigravity-plugin/plugin.json; do
  grep -q "\"version\": \"$version\"" "$manifest" ||
    { echo "$manifest is not at version $version" >&2; exit 1; }
done
export MACOSX_DEPLOYMENT_TARGET=11.0
rm -rf release-out && mkdir release-out
sed -i '' "s/^version=.*/version=$version/" "$conf"
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --target "$target"
  archive="release-out/agent-lamp-$version-$target.tar.gz"
  COPYFILE_DISABLE=1 tar -czf "$archive" -C "target/$target/release" agent-lamp
  sum=$(shasum -a 256 "$archive" | cut -d ' ' -f 1)
  sed -i '' "s/^\(sha256_$(echo "$target" | tr - _)\)=.*/\1=$sum/" "$conf"
done
ls -lh release-out
