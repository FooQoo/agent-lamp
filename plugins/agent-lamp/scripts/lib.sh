# Shared by the scripts here. Expects $here, this folder.
# Sets $binary and $log, and defines fetch.

value() { sed -n "s/^$1=//p" "$here/../release.conf"; }

version=$(value version)
# One copy for all agents that have this plugin.
data="${AGENT_LAMP_HOME:-$HOME/.config/agent-lamp}"
log="$data/fetch.log" # present only after a failure
binary="${AGENT_LAMP_BIN:-$data/bin/$version/agent-lamp}"

target() {
  case "$(uname -s)" in
    Darwin)
      # An Intel shell on Apple silicon reports x86_64; ask the hardware.
      if [ "$(uname -m)" = arm64 ] || [ "$(sysctl -n hw.optional.arm64 2>/dev/null)" = 1 ]; then
        echo aarch64-apple-darwin
      else
        echo x86_64-apple-darwin
      fi ;;
  esac
}

# Downloads the pinned version for this machine, checks it, and puts it in place
# in one step. Runs in a subshell so that the caller keeps its own traps.
fetch() (
  mkdir -p "$data/bin" || exit 1
  work="$data/fetching"
  # One download at a time. A leftover from a crash is old.
  [ -n "$(find "$work" -maxdepth 0 -mmin +10 2>/dev/null)" ] && rm -rf "$work"
  if ! mkdir "$work" 2>/dev/null; then
    waited=0
    while [ -d "$work" ] && [ $waited -lt 150 ]; do sleep 1; waited=$((waited + 1)); done
    [ -x "$binary" ]; exit
  fi
  trap 'rm -rf "$work"' EXIT
  trap 'exit 1' HUP INT TERM
  [ -x "$binary" ] && exit 0
  fail() { echo "$1" > "$log"; exit 1; }

  target=$(target)
  [ -n "$target" ] || fail "this system is not supported yet: $(uname -sm)"
  sum=$(value "sha256_$(echo "$target" | tr - _)")
  [ -n "$sum" ] || fail "version $version has no build for $target"
  # AGENT_LAMP_RELEASE_URL is for development; the checksum still has to match.
  url="${AGENT_LAMP_RELEASE_URL:-$(value url)}"
  [ -n "$url" ] || fail "version $version has not been released yet"
  allowed='=https'
  [ -n "$AGENT_LAMP_RELEASE_URL" ] && allowed='=https,http,file'

  archive="agent-lamp-$version-$target.tar.gz"
  curl -fsSL --proto "$allowed" --connect-timeout 10 --max-time 120 \
    -o "$work/$archive" "$url/$archive" </dev/null 2>"$work/curl" ||
    fail "download failed: $(tail -n 1 "$work/curl")"
  got=$(shasum -a 256 "$work/$archive" | cut -d ' ' -f 1)
  [ "$got" = "$sum" ] || fail "the download does not match its checksum and was not used"
  # The licenses of its libraries come with it.
  mkdir "$work/new" && tar -xzf "$work/$archive" -C "$work/new" </dev/null 2>/dev/null &&
    chmod 755 "$work/new/agent-lamp" || fail "the archive cannot be unpacked"
  rm -rf "$data/bin/$version"
  mv "$work/new" "$data/bin/$version" || fail "cannot write to $data"
  rm -f "$log"
  # Sessions that began before an update keep using their older version for a while.
  find "$data/bin" -mindepth 1 -maxdepth 1 ! -name "$version" -mtime +14 -exec rm -rf {} +
)
