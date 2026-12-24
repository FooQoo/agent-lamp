---
description: Open the Agent Lamp board in the browser, starting it if needed.
disable-model-invocation: true
allowed-tools: Bash
---

Run this command once with the Bash tool:

```bash
CLAUDE_PLUGIN_DATA="${CLAUDE_PLUGIN_DATA}" sh "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp" open
```

Then tell the user the board is open at the printed address. If the command fails, show its message. Answer in the user's language, in one or two sentences.
