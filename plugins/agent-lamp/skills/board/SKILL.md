---
name: board
description: Open the Agent Lamp status board, show its QR code for an iPad or phone, or stop it. Use only when the user asks for Agent Lamp or its board, for example "open Agent Lamp", "Agent Lampを開いて", "Agent LampのQRを出して".
argument-hint: "[open | qr | stop]"
allowed-tools: Bash(sh *agent-lamp*)
---

!`sh "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp" skills`

If the instructions are not shown above, run `sh <plugin>/scripts/agent-lamp skills` and follow its output. `<plugin>` is the absolute path of the folder two levels above this file's folder.

What the user asked for: $ARGUMENTS
