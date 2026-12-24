#!/bin/sh
# Claude Code hook -> agent-lamp. Must never fail, block or print anything:
# any error (server down, jq missing, bad input) just exits 0.
URL="${AGENT_LAMP_URL:-http://127.0.0.1:47615/v1/events}"
JQ=/opt/homebrew/bin/jq
[ -x "$JQ" ] || JQ=jq
DIR=$(cd "$(dirname "$0")" && pwd)

input=$(cat)
ev=$(printf '%s' "$input" | "$JQ" -r '.hook_event_name // empty' 2>/dev/null) || exit 0

# Chat title (not the conversation): the custom title from the hook if set, otherwise the
# last custom-title / ai-title record near the end of the transcript. Skipped on frequent
# tool events; the server keeps the last known title.
title=""
case "$ev" in
  PreToolUse|PostToolUse|PostToolUseFailure|SubagentStart|SubagentStop) ;;
  *)
    title=$(printf '%s' "$input" | "$JQ" -r '.session_title // empty' 2>/dev/null)
    tp=$(printf '%s' "$input" | "$JQ" -r '.transcript_path // empty' 2>/dev/null)
    if [ -z "$title" ] && [ -f "$tp" ]; then
      recs=$(tail -c 8000000 -- "$tp" 2>/dev/null | grep -a -E '"type":"(custom|ai)-title"')
      title=$(printf '%s\n' "$recs" | grep -a '"type":"custom-title"' | tail -1 | "$JQ" -r '.customTitle // empty' 2>/dev/null)
      [ -n "$title" ] || title=$(printf '%s\n' "$recs" | grep -a '"type":"ai-title"' | tail -1 | "$JQ" -r '.aiTitle // empty' 2>/dev/null)
    fi
    ;;
esac

body=$(printf '%s' "$input" | "$JQ" -c --arg title "$title" -f "$DIR/claude-code.jq" 2>/dev/null) || exit 0
[ -n "$body" ] || exit 0
curl -s -m 1 -o /dev/null -H 'Content-Type: application/json' --data-binary "$body" "$URL" >/dev/null 2>&1
exit 0
