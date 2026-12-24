# Agent Lamp

Agent Lamp is a board that shows which coding agent chats are working, waiting for the user, or done. Do the one thing the user asked for; when they named nothing, open the board. Run its command once:

| The user wants | Command |
|---|---|
| to see the board | `{command} open` |
| the QR code, or the board on an iPad or phone | `{command} open --pair` |
| to stop the board until it is opened again | `{command} stop` |
| to try it with sample cards, or to remove them | `{command} demo`, `{command} demo --clear` |

- `open` starts a server on this computer and opens the browser. In a sandbox, ask to run it outside.
- The QR code and its link are private: anyone who has them can see the board. Do not read that page or repeat the link; tell the user to scan the code in the page that opened.
- If a command fails, show its message. Do not try other ways to start or stop the board.
- Answer in the user's language, in one or two sentences.
