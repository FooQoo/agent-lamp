#!/bin/sh
# Writes release-out/release.conf: the version and the checksums of the archives there.
# It is part of a release. The plugin reads it to learn what to download.
set -eu
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
{
  echo "version=$version"
  for archive in release-out/agent-lamp-"$version"-*.tar.gz; do
    target=${archive#release-out/agent-lamp-"$version"-}
    target=${target%.tar.gz}
    echo "sha256_$(echo "$target" | tr - _)=$(shasum -a 256 "$archive" | cut -d ' ' -f 1)"
  done
} > release-out/release.conf
cat release-out/release.conf
