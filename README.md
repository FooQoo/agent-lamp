<img src="assets/icon.png" alt="A firefly drawn in one line of neon, blue wings and a yellow glowing belly" width="128">

# Agent Lamp

A board you can read from across the room. It shows which Claude Code, Codex, and Antigravity sessions are working, which wait for you, and which are done. Leave it open on a second screen, an iPad, or a phone.

[日本語](README.ja.md)

- **Yellow**: waiting for you, with the reason: a permission, a question, or a plan to approve.
- **Green**: done.
- **Dark blue**: working, with the current tool and the subagents that are running.

Work that goes on in the background, such as a shell command, is counted on the card, also after the chat is done.

The cards always fill the screen, in any shape, and their text is as large as fits. The chat that stopped just now is the largest. Each card shows how long the chat has waited and the total time since you made the request. After five minutes bright cards turn dark, and the whole board shifts a little every two minutes, to protect the screen from burn-in. There is no sound.

The × in a card's corner hides it on that device until its state changes, so a chat that needs you comes back. Without news, a finished chat's card leaves after an hour and any other card after six.

The board uses the language of the device that shows it: English or Japanese.

## Install

Agent Lamp is a plugin for Claude Code, Codex, and Antigravity (`agy`) on macOS (Apple silicon and Intel). It is not released yet; see [Development](#development) to run it from this repository.

You do not edit any settings by hand. At the first session, the plugin downloads the program for your Mac in the background and checks it against the checksum in the plugin. The board starts by itself when a session does something, and stops after 30 minutes with no cards and no open page.

| Command | What it does |
|---|---|
| `/agent-lamp:board` | Opens the board, and starts it if needed |
| `/agent-lamp:board qr` | Shows a QR code to open the board on an iPad or phone |
| `/agent-lamp:board stop` | Stops the board until you open it again |

You can also ask in words, such as “open Agent Lamp”; in Codex, that is the way. Codex runs a plugin's hooks only after you trust them: run `/hooks` once after you install or update the plugin.

All tools share one board, and each card says which tool it belongs to. Install the plugin in any of them.

### Antigravity

Antigravity's hooks do not tell when it waits for your approval; the status line of its command line does. After you install the plugin, enter this once in `agy`:

```text
/statusline sh ~/.gemini/config/plugins/agent-lamp/scripts/agent-lamp status-line --agent agy
```

It replaces the status line with the model and the context used. Without it, cards still show working, questions, and done, but not approvals, and a turn you cancel stays on the board as working. The Antigravity app has no status line, so the same holds there.

After you install or change the plugin, start a new session or run `/reload-plugins` in the open ones.

## Show it on an iPad or phone

1. In Claude Code, run `/plugin configure agent-lamp@agent-lamp`, turn on **Show on home network**, and start a new session. If you use only Codex, run `echo 1 > ~/.config/agent-lamp/lan` and restart the board.
2. Run `/agent-lamp:board qr` and scan the code. The device has to be on the same Wi-Fi.
3. In Safari, choose **Share** → **Add to Home Screen** to open it full screen, and set **Auto-Lock** to **Never**.

Add `?lang=en` or `?lang=ja` to the address to choose the language, and `fresh=10` to keep cards bright for ten minutes. The address already has a `?`, so join them with `&`.

On this Mac, the board can also be installed as an app from the browser's address bar or menu. It opens even while the board is stopped, and connects when the board is back.

## Uninstall

Stop the board and remove the plugin. The program, the private link's token, and the logs stay in `~/.config/agent-lamp`, because all tools share them; delete that folder to remove everything.

## Privacy

- The board receives the folder's name, the chat's name, tool names, and the kinds of subagents and background tasks. Prompts, answers, commands, and other tool input never leave the hook.
- Events are accepted only from this machine. Nothing is sent to the internet except the download of the program.
- The network board is off by default. It is read-only and needs the private link. It uses plain HTTP, so turn it on only on a network you trust. To make a new link, delete `~/.config/agent-lamp/token` and restart the board.

## Other agents

Any program on this machine can send events:

```http
POST http://127.0.0.1:47615/v1/events
Content-Type: application/json

{"source": "my-agent", "session": "42", "project": "shop", "title": "Fix the checkout page",
 "state": "waiting", "reason": "permission", "detail": "Bash", "at": 1798000000000}
```

- `state`: `working`, `waiting`, `done`, or `ended`, which removes the card.
- `reason` (optional): `thinking`, `tool`, `permission`, `question`, `plan_approval`, `input`, `reply`, `error`, or `interrupted`. `detail` is the tool or the error code.
- `at` (optional): Unix milliseconds. Events that arrive late are put in order by it.
- Background tasks: `"tasks": [{"id": "1", "type": "shell"}]` is the whole list each time; `"task"` adds one.
- A subagent: `"subagent": {"id": "a1", "type": "Explore", "status": "running"}`, later `"stopped"`. Events from inside it carry `"agent": "a1"`.

## Development

```sh
cargo test                                        # rules, hooks, server, and the plugin's scripts
node --test web/test/*.mjs                        # the page's logic
pnpm --dir e2e install && pnpm --dir e2e test     # hooks to screen, in Chromium and in WebKit as an iPad
cargo clippy --all-targets -- -D warnings
claude plugin validate plugins/agent-lamp
```

In `e2e/`, every test starts its own board and feeds it through the real hook command, so tests run side by side and never touch the board you use. Do not wait for fixed times there: wait for what the page shows, and move its clock with `page.clock`.

Run the plugin from this repository with your own build. The other home and port keep it apart from the board you use:

```sh
cargo build
AGENT_LAMP_BIN="$PWD/target/debug/agent-lamp" AGENT_LAMP_HOME=/tmp/agent-lamp AGENT_LAMP_PORT=48615 \
  claude --plugin-dir plugins/agent-lamp
```

`agent-lamp demo` shows sample cards. `scripts/package.sh` builds the release archives and writes their checksums into the plugin; `url` in `plugins/agent-lamp/release.conf` says where to download them.

A module uses only the layers below it, and `tests/module_directions.rs` checks that:

| Layer | Modules |
|---|---|
| Entrances | `cli`, `server`, `agent` (the hook), and their helpers `autostart` and `skills` |
| Domain | `domain`: events and the rules of the board, without I/O |
| Foundation | `foundation`: settings, clock, files, the local HTTP client |

The plugin's skill is only an entry: it runs `agent-lamp skills`, and the instructions are in `src/skills/main.md`.

To add a language, add it to `WORDS` in `web/board.js` and `src/server/pairing.rs`.
