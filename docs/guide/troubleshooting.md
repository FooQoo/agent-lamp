# Troubleshooting

## The board says “No sessions”

Sessions that were open before you installed the plugin do not know about it. Run `/reload-plugins` in them, or start a new session, and then let the agent do something: a card appears with its first news.

In Codex, run `/hooks` and check that the hooks of Agent Lamp are trusted.

If you stopped the board earlier, hooks leave it alone. Open it again.

## “Cannot reach the board”

The page tries again by itself. If it does not come back:

- Open the board on the computer with `/agent-lamp:board`.
- On another device, check that the computer is awake and on the same Wi-Fi.
- Look at the end of `~/.config/agent-lamp/server.log`. If it says that the address or port is already in use, another program has it; choose another with [`AGENT_LAMP_PORT`](./settings#environment-variables).

## The iPad does not open the link

- Check that **Show on home network** is on, and that you started a new session after that.
- On a Mac, the QR page lists a second link with the address in numbers. Try that one if the name ending in `.local` does not open.
- If the firewall is on, allow incoming connections for `agent-lamp`. Windows asks the first time: allow private networks. On Linux, open port 47616.
- A session in WSL is on a network of its own, which other devices do not reach. Run the agent on Windows itself to use the board on them.
- Some guest networks keep devices apart. Use another network.

A page that says 403 has an old or incomplete link. Scan the QR code again.

## The program was not set up

`~/.config/agent-lamp/fetch.log` says why the download failed. New sessions try again after 30 minutes; opening the board tries at once.

## A card says it is at work, but nothing happens

- When the plugin itself was updated, Codex stops its hooks until you trust them again. Run `/hooks` in Codex.
- In Codex, a turn that ended with an error does not tell the board. See [Claude Code and Codex](./tools).
- An agent that was closed by force cannot say goodbye. Hide the card with ×; it leaves by itself after six hours.

## The Home Screen icon looks old

iPadOS keeps the icon it had when you added it. Remove it, open the board in Safari, and add it again.
