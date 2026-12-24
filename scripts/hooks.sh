#!/bin/sh
# Add or remove the agent-lamp hooks in ~/.claude/settings.json, keeping everything else.
# Usage: scripts/hooks.sh diff | install | uninstall
set -eu
SETTINGS="${CLAUDE_SETTINGS:-$HOME/.claude/settings.json}"
CMD="$(cd "$(dirname "$0")/.." && pwd)/adapters/claude-code.sh"
EVENTS='["UserPromptSubmit","PreToolUse","PostToolUse","PostToolUseFailure","PermissionRequest","PermissionDenied","Notification","Elicitation","Stop","StopFailure","Interrupt","SessionEnd","SubagentStart","SubagentStop"]'
TMP=$(mktemp)
trap 'rm -f "$TMP"' EXIT

strip='.hooks |= ((. // {}) | with_entries(.value |= map(select(all(.hooks[]?; (.command // "") | contains("agent-lamp/adapters/") | not)))) | with_entries(select(.value | length > 0)))'
add='reduce ($events | fromjson)[] as $ev (.; .hooks[$ev] = ((.hooks[$ev] // []) + [{"hooks":[{"type":"command","command":$c,"async":true,"timeout":3}]}]))'

case "${1:-diff}" in
  diff)      jq --arg c "$CMD" --arg events "$EVENTS" "$strip | $add" "$SETTINGS" > "$TMP"; diff -u "$SETTINGS" "$TMP" || true ;;
  install)   jq --arg c "$CMD" --arg events "$EVENTS" "$strip | $add" "$SETTINGS" > "$TMP" ;;
  uninstall) jq "$strip" "$SETTINGS" > "$TMP" ;;
  *) echo "usage: $0 diff|install|uninstall" >&2; exit 1 ;;
esac

if [ "${1:-diff}" != diff ]; then
  jq empty "$TMP"
  cp "$SETTINGS" "$SETTINGS.bak-agent-lamp"
  cat "$TMP" > "$SETTINGS"
  echo "updated $SETTINGS (backup: $SETTINGS.bak-agent-lamp)"
fi
