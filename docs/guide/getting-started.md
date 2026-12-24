# Install and start

You need Claude Code or Codex on macOS 11, Windows 10, or Linux, or something newer. Intel, AMD, and ARM processors all work. You do not need Node.js, Rust, or Homebrew.

## Claude Code

1. Add the marketplace and install the plugin, in a terminal:

   ```sh
   claude plugin marketplace add FooQoo/agent-lamp
   claude plugin install agent-lamp@agent-lamp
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

2. Run `/hooks` in Codex and trust the hooks of Agent Lamp. Codex runs a plugin's hooks only after that. It asks again if a file of the plugin changes, which is rare.
3. Say “open Agent Lamp”.

## What happens at the first session

The plugin downloads the program for your computer in the background and compares it with the checksum of the release. A program that does not match is not used. Your session does not wait for this; cards appear once the program is there.

From then on the board starts by itself when a session does something. It stops after 30 minutes without cards and without an open page.

## Leave it on a screen

Move the browser window to the second screen and make it full screen with <kbd>⌃⌘F</kbd> on a Mac or <kbd>F11</kbd> on Windows and Linux. For another device, see [iPad, phone, and app](./devices).

## Update

The program updates itself: once a day, a new session looks for a newer release. The board is replaced, keeps its cards, and open pages reload by themselves.

The plugin around it rarely changes. To update it too:

```sh
claude plugin marketplace update agent-lamp
claude plugin update agent-lamp@agent-lamp
```

In Codex:

```sh
codex plugin marketplace upgrade agent-lamp
codex plugin add agent-lamp@agent-lamp
```

Codex may also do this by itself. After an update of the plugin, it wants you to trust the hooks again with `/hooks`.

## Uninstall

1. Stop the board with `/agent-lamp:board stop`.
2. Remove the plugin: `claude plugin uninstall agent-lamp@agent-lamp`, `codex plugin remove agent-lamp@agent-lamp`.
3. Delete `~/.config/agent-lamp`. The program, the private link's token, and the log are there, because both tools share them.
