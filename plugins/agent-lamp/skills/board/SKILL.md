---
name: board
description: Open the Agent Lamp status board, show its QR code for an iPad or phone, or stop it. Use only when the user asks for Agent Lamp or its board, for example "open Agent Lamp", "Agent Lampを開いて", "Agent LampのQRを出して".
argument-hint: "[open | qr | stop]"
allowed-tools: Bash(sh *agent-lamp*), PowerShell(powershell *agent-lamp.ps1*)
---

Run the program's own instructions and follow what they say:

- `sh "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp" skills`
- In PowerShell, when there is no `sh`: `powershell -NoProfile -ExecutionPolicy Bypass -File "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp.ps1" skills`

If a path above still has a `$` in it, put in the absolute path of the folder two levels above this file's folder.

What the user asked for: $ARGUMENTS
