# Shared by the scripts here. Expects $here, this folder.
# Sets $binary and $log, and defines due and fetch.

# One copy for all agents that have this plugin.
data="${AGENT_LAMP_HOME:-$HOME/.config/agent-lamp}"
# In Git Bash, tar takes the drive in C:\... for another computer.
command -v cygpath >/dev/null && data=$(cygpath -u "$data")
log="$data/fetch.log" # present only after a failure
program=agent-lamp
case "$(uname -s)" in MINGW* | MSYS* | CYGWIN*) program=agent-lamp.exe ;; esac

# The version to run, and its checksums. They come with each release and not with the
# plugin: Codex wants a plugin trusted again when any of its files changes.
conf="$data/release.conf"
releases=https://github.com/FooQoo/agent-lamp/releases
value() { sed -n "s/^$1=//p" "$conf" 2>/dev/null; }

locate() {
  version=$(value version)
  binary="${AGENT_LAMP_BIN:-$data/bin/${version:-none}/$program}"
}
locate

# Whether there is something to download: the program, or once a day a newer one.
due() {
  [ -x "$binary" ] || return 0
  [ -z "$AGENT_LAMP_BIN" ] && [ -z "$(find "$conf" -mmin -1440 2>/dev/null)" ]
}

target() {
  machine=$(uname -m)
  case "$(uname -s)" in
    Darwin)
      # An Intel shell on Apple silicon reports x86_64; ask the hardware.
      [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ] && machine=arm64
      system=apple-darwin ;;
    Linux) system=unknown-linux-musl ;;
    MINGW* | MSYS* | CYGWIN*)
      # An emulated shell sees another processor. That build then runs emulated too.
      case "$PROCESSOR_ARCHITEW6432 $PROCESSOR_ARCHITECTURE" in *ARM64*) machine=arm64 ;; esac
      system=pc-windows-msvc ;;
    *) return ;;
  esac
  case "$machine" in
    arm64 | aarch64) echo "aarch64-$system" ;;
    x86_64 | amd64) echo "x86_64-$system" ;;
  esac
}

checksum() {
  # From the input: a name with a backslash would change the output.
  if command -v sha256sum >/dev/null; then sha256sum; else shasum -a 256; fi < "$1" | cut -d ' ' -f 1
}

# Downloads the newest version for this machine, checks it, and puts it in place in one step.
# After a failure, everything is as before. Runs in a subshell so that the caller
# keeps its own traps.
fetch() (
  mkdir -p "$data/bin" || exit 1
  work="$data/fetching"
  # One download at a time. A leftover from a crash is old.
  [ -n "$(find "$work" -maxdepth 0 -mmin +10 2>/dev/null)" ] && rm -rf "$work"
  if ! mkdir "$work" 2>/dev/null; then
    waited=0
    while [ -d "$work" ] && [ $waited -lt 150 ]; do sleep 1; waited=$((waited + 1)); done
    locate
    [ -x "$binary" ]; exit
  fi
  trap 'rm -rf "$work"' EXIT
  trap 'exit 1' HUP INT TERM
  locate
  due || exit 0
  fail() { echo "$1" > "$log"; exit 1; }
  # AGENT_LAMP_RELEASE_URL is for development; the checksum still has to match.
  allowed='=https'
  [ -n "$AGENT_LAMP_RELEASE_URL" ] && allowed='=https,http,file'
  get() {
    curl -fsSL --proto "$allowed" --connect-timeout 10 --max-time 120 \
      -o "$work/$2" "$1/$2" </dev/null 2>"$work/curl" ||
      fail "download failed: $(tail -n 1 "$work/curl")"
  }

  get "${AGENT_LAMP_RELEASE_URL:-$releases/latest/download}" release.conf
  conf="$work/release.conf"
  locate
  case "$version" in
    '' | .* | *..* | *[!0-9.]*) fail "the newest release cannot be read" ;;
  esac
  if [ ! -x "$binary" ]; then
    target=$(target)
    [ -n "$target" ] || fail "this system is not supported yet: $(uname -sm)"
    sum=$(value "sha256_$(echo "$target" | tr - _)")
    [ -n "$sum" ] || fail "version $version has no build for $target"
    archive="agent-lamp-$version-$target.tar.gz"
    get "${AGENT_LAMP_RELEASE_URL:-$releases/download/v$version}" "$archive"
    [ "$(checksum "$work/$archive")" = "$sum" ] ||
      fail "the download does not match its checksum and was not used"
    # The licenses of its libraries come with it.
    mkdir "$work/new" && tar -xzf "$work/$archive" -C "$work/new" </dev/null 2>/dev/null &&
      chmod 755 "$work/new/$program" || fail "the archive cannot be unpacked"
    rm -rf "$data/bin/$version"
    mv "$work/new" "$data/bin/$version" || fail "cannot write to $data"
  fi
  # From here on, the scripts run the new version.
  mv "$conf" "$data/release.conf" || fail "cannot write to $data"
  rm -f "$log"
  # Older ones stay for a while: a board may still run from one.
  find "$data/bin" -mindepth 1 -maxdepth 1 ! -name "$version" -mtime +14 -exec rm -rf {} +
)
