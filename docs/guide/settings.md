# Commands and settings

## Commands

| In Claude Code | What it does |
|---|---|
| `/agent-lamp:board` | Opens the board, and starts it if needed |
| `/agent-lamp:board qr` | Shows the QR code for another device |
| `/agent-lamp:board stop` | Stops the board. It stays stopped until you open it again |

In both tools you can ask for the same in words.

## Plugin option

| Option | Default | What it does |
|---|---|---|
| **Show on home network** | Off | Also shows the board, read-only, to devices on your network that have the private link |

A change takes effect with the next new session.

## Files

Everything is in `~/.config/agent-lamp`. On Windows, `~` is your user folder, such as `C:\Users\you`.

| File | What it is |
|---|---|
| `bin/` | The program, one folder for each version |
| `release.conf` | The version in use and its checksums, from the newest release |
| `token` | The secret part of the private link |
| `lan` | `1` while the network board is on |
| `paused` | There while you keep the board stopped |
| `server.log` | Messages of the board |
| `fetch.log` | Why the last download failed. Not there when all is well |

## Environment variables

You rarely need these. Set them where your agent starts, so that its hooks receive them.

| Variable | Default | What it does |
|---|---|---|
| `AGENT_LAMP_PORT` | `47615` | The port on this computer. The network board uses the next one |
| `AGENT_LAMP_HOME` | `~/.config/agent-lamp` | The folder above |
| `AGENT_LAMP_LAN` | | `1` or `0`: overrides the plugin option |
| `AGENT_LAMP_BIN` | | Runs this program instead of the downloaded one |
| `AGENT_LAMP_NO_BROWSER` | | When set, `open` prints the address and opens nothing |
