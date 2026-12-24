---
description: Stop the Agent Lamp board until it is opened again.
disable-model-invocation: true
allowed-tools: Bash
---

Run this command once with the Bash tool:

```bash
CLAUDE_PLUGIN_DATA="${CLAUDE_PLUGIN_DATA}" sh "${CLAUDE_PLUGIN_ROOT}/scripts/agent-lamp" stop
```

Then tell the user it stays stopped until they run /agent-lamp:open. If the command fails, show its message. Answer in the user's language, in one or two sentences.
