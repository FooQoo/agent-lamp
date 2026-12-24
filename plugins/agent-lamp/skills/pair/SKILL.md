---
description: Show the QR code that opens the Agent Lamp board on an iPad or phone.
disable-model-invocation: true
allowed-tools: Bash
---

Run this command once with the Bash tool:

```bash
CLAUDE_PLUGIN_DATA="${CLAUDE_PLUGIN_DATA}" sh "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp" open --pair
```

Then tell the user to scan the code in the page that opened. The code is private: do not read the page or repeat its link. If the command fails, show its message. Answer in the user's language, in one or two sentences.
