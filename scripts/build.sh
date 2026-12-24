#!/bin/sh
# Usage: build.sh <target>. Builds the program for a Rust target and puts its archive
# into release-out/. On a Mac it builds for macOS and Linux, on Windows (in Git Bash)
# for Windows.
set -eu
target=${1:?usage: build.sh <target>}
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
native() { if command -v cygpath >/dev/null; then cygpath -w "$1"; else echo "$1"; fi; }

# Panic messages name source files; keep the folders of this computer out of them.
cargo_home=$(native "${CARGO_HOME:-$HOME/.cargo}")
flags="--remap-path-prefix=$cargo_home=/cargo
--remap-path-prefix=$(native "$(rustc --print sysroot)")=/rust
--remap-path-prefix=$(native "$PWD")=/agent-lamp"
program=agent-lamp
case "$target" in
  *-apple-darwin) export MACOSX_DEPLOYMENT_TARGET=11.0 ;;
  # One file that runs on every Linux. Rust brings all that is needed to link it.
  *-linux-musl) flags="$flags
-Clinker=rust-lld
-Clinker-flavor=ld.lld
-Clink-self-contained=yes" ;;
  # Without the runtime library that not every Windows has.
  *-windows-msvc) program=agent-lamp.exe; flags="$flags
-Ctarget-feature=+crt-static" ;;
esac

rustup target add "$target"
CARGO_ENCODED_RUSTFLAGS=$(printf '%s' "$flags" | tr '\n' '\037') \
  cargo build --release --locked --target "$target"
built="target/$target/release/$program"
for home in "$HOME" "$(native "$HOME")"; do
  if grep -aqF "$home" "$built"; then
    echo "the program for $target names your home folder" >&2; exit 1
  fi
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp "$built" LICENSE "$work"
python=$(command -v python3 || command -v python)
"$python" scripts/notices.py "$target" > "$work/THIRD-PARTY-NOTICES.txt"
mkdir -p release-out
# The numbers instead of names keep this computer's user out of the archive.
case "$(tar --version)" in
  *bsdtar*) owner='--uid 0 --gid 0 --uname root --gname root' ;;
  *) owner='--owner=root:0 --group=root:0 --mode=755' ;;
esac
# shellcheck disable=SC2086 # several options
COPYFILE_DISABLE=1 tar -czf "release-out/agent-lamp-$version-$target.tar.gz" $owner \
  -C "$work" "$program" LICENSE THIRD-PARTY-NOTICES.txt
ls -l release-out
