---
name: agent-lamp
description: Open, pair, or stop the Agent Lamp status board. Use only when the user asks for Agent Lamp or its board by name.
---

The program is `../../scripts/agent-lamp`, relative to the folder of this file. Use its absolute path. It starts a local server and opens the browser, so ask to run it outside the sandbox.

- Open the board: `sh <path> open`
- Show the QR code for an iPad or phone: `sh <path> open --pair`. The code is private: do not read the page or repeat its link.
- Stop the board until it is opened again: `sh <path> stop`

Run only what the user asked for, once. If it fails, show its message. Answer in the user's language, in one or two sentences.
