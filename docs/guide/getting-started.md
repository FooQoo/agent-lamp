# Install and start

You need a Mac and Claude Code or Codex. You do not need Node.js, Rust, or Homebrew.

## Claude Code

1. Add the marketplace and install the plugin:

   ```text
   /plugin marketplace add FooQoo/agent-lamp
   /plugin install agent-lamp@agent-lamp
   ```

2. Start a new session, or run `/reload-plugins` in the open ones.
3. Run `/agent-lamp:board` to open the board.

You can also just say “open Agent Lamp”.

## Codex

1. Add the marketplace and install the plugin, in a terminal:

   ```sh
   codex plugin marketplace add FooQoo/agent-lamp
   codex plugin add agent-lamp@agent-lamp
   ```

2. Run `/hooks` in Codex and trust the hooks of Agent Lamp. Codex runs a plugin's hooks only after that, and asks again after each update of the plugin.
3. Say “open Agent Lamp”.

## What happens at the first session

The plugin downloads the program for your Mac in the background and compares it with the checksum it carries. A program that does not match is not used. Your session does not wait for this; cards appear once the program is there.

From then on the board starts by itself when a session does something. It stops after 30 minutes without cards and without an open page.

## Leave it on a screen

On the Mac, move the browser window to the second screen and make it full screen with <kbd>⌃⌘F</kbd>. For another device, see [iPad, phone, and app](./devices).

## Update

Update the plugin as you update any other. The next new session replaces the running board, keeps its cards, and open pages reload by themselves.

## Uninstall

1. Stop the board with `/agent-lamp:board stop`.
2. Remove the plugin from each tool.
3. Delete `~/.config/agent-lamp`. The program, the private link's token, and the log are there, because both tools share them.
