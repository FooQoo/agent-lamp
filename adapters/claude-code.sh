#!/bin/sh
# Claude Code hook -> agent-lamp. Must never fail, block or print anything:
# any error (server down, jq missing, bad input) just exits 0.
URL="${AGENT_LAMP_URL:-http://127.0.0.1:47615/v1/events}"
JQ=/opt/homebrew/bin/jq
[ -x "$JQ" ] || JQ=jq
DIR=$(cd "$(dirname "$0")" && pwd)

body=$("$JQ" -c -f "$DIR/claude-code.jq" 2>/dev/null) || exit 0
[ -n "$body" ] || exit 0
curl -s -m 1 -o /dev/null -H 'Content-Type: application/json' --data-binary "$body" "$URL" >/dev/null 2>&1
exit 0
