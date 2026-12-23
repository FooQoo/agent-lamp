#!/bin/sh
# Start the agent-lamp server at login (launchd LaunchAgent).
# Usage: scripts/autostart.sh install | uninstall | start | stop | status
# stop: stops until the next login (or start). uninstall: no more autostart.
set -eu
LABEL=com.fooqoo.agent-lamp
PLIST="$HOME/Library/LaunchAgents/$LABEL.plist"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
LOG="$HOME/Library/Logs/agent-lamp.log"
DOMAIN="gui/$(id -u)"

case "${1:-status}" in
  install)
    # launchd has no nodenv in PATH: pin the real node binary (re-run install after changing Node versions)
    NODE=$(nodenv which node 2>/dev/null || command -v node)
    cat > "$PLIST" <<PL
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>$LABEL</string>
  <key>ProgramArguments</key><array><string>$NODE</string><string>$ROOT/server.mjs</string></array>
  <key>WorkingDirectory</key><string>$ROOT</string>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ThrottleInterval</key><integer>10</integer>
  <key>StandardOutPath</key><string>$LOG</string>
  <key>StandardErrorPath</key><string>$LOG</string>
</dict>
</plist>
PL
    plutil -lint "$PLIST" >/dev/null
    launchctl bootout "$DOMAIN/$LABEL" 2>/dev/null || true
    launchctl bootstrap "$DOMAIN" "$PLIST"
    echo "installed $PLIST (node: $NODE, log: $LOG)"
    ;;
  uninstall)
    launchctl bootout "$DOMAIN/$LABEL" 2>/dev/null || true
    rm -f "$PLIST"
    echo "removed $LABEL"
    ;;
  stop)
    launchctl bootout "$DOMAIN/$LABEL" 2>/dev/null || true
    echo "stopped (starts again at next login; run 'start' to start now)"
    ;;
  start)
    [ -f "$PLIST" ] || { echo "not installed: run install" >&2; exit 1; }
    launchctl bootstrap "$DOMAIN" "$PLIST" 2>/dev/null || launchctl kickstart "$DOMAIN/$LABEL"
    echo "started"
    ;;
  status)
    launchctl print "$DOMAIN/$LABEL" 2>/dev/null | grep -E 'state =|pid =' || echo "not loaded"
    ;;
  *) echo "usage: $0 install|uninstall|start|stop|status" >&2; exit 1 ;;
esac
