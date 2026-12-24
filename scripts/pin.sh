#!/bin/sh
# Writes the version, the address, and the checksums of the archives in release-out/
# into the plugin. It downloads only what is pinned here.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
repository=$(sed -n 's/^repository = "\(.*\)"$/\1/p' Cargo.toml)
{
  echo "# The binary this plugin runs. Written by scripts/pin.sh."
  echo "version=$version"
  echo "# Where the archives are."
  echo "url=$repository/releases/download/v$version"
  for archive in release-out/agent-lamp-"$version"-*.tar.gz; do
    target=${archive#release-out/agent-lamp-"$version"-}
    target=${target%.tar.gz}
    echo "sha256_$(echo "$target" | tr - _)=$(shasum -a 256 "$archive" | cut -d ' ' -f 1)"
  done
} > plugins/agent-lamp/release.conf
cat plugins/agent-lamp/release.conf
