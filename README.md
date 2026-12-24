<div align="center">

<img src="docs/public/logo.svg" alt="Agent Lamp logo: a firefly drawn in one green line, with a drop of light in its belly" width="112">

# Agent Lamp

**See from across the room which agent needs you.**

Agent Lamp is a board for your iPad or second screen. It shows which Claude Code and Codex sessions are working, which wait for you, and which are done. Leave it open, and get on with something else until it lights up.

[日本語](README.ja.md) · [Website](https://fooqoo.github.io/agent-lamp/) · [Guide](docs/guide/index.md) · [Developer guide](docs/dev/index.md) · [License](LICENSE)

![Local only](https://img.shields.io/badge/data-local%20only-0b7a3b)
![Claude Code and Codex](https://img.shields.io/badge/agents-Claude%20Code%20%7C%20Codex-0b7a3b)
![macOS, Windows, and Linux](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-0b7a3b)

<img src="docs/images/en/mixed-device.png" alt="The board on an iPad: two green cards that are done, a dimmed one that waits, and three dark blue ones at work" width="820">

</div>

## What is Agent Lamp?

An agent works for minutes at a time, and then it needs you: to allow a command, or to answer a question. If you are not looking at that window, it waits, and so does the work.

Agent Lamp puts every session on a screen you can see from where you are.

- **Yellow** waits for you, to allow a tool or to reply.
- **Green** is done.
- **Dark blue** is at work, with the tool it uses and the subagents that are running.

The cards fill the whole screen, and the chat that stopped just now is the largest. After five minutes a bright card turns dark, so the screen stays calm and does not burn in. There is no sound. [Reading the board](docs/guide/board.md) explains every part of a card.

<table>
<tr>
<td><img src="docs/images/en/working.png" alt="Three chats at work, in dark blue"></td>
<td><img src="docs/images/en/done.png" alt="A chat that is done fills the screen in green"></td>
<td><img src="docs/images/en/many.png" alt="Twelve chats on one screen"></td>
</tr>
<tr>
<td align="center">At work</td>
<td align="center">Done</td>
<td align="center">Twelve at once</td>
</tr>
</table>

## Install

Agent Lamp is a plugin for Claude Code and Codex on macOS, Windows, and Linux. Install it from a terminal. For Claude Code:

```sh
claude plugin marketplace add FooQoo/agent-lamp
claude plugin install agent-lamp@agent-lamp
```

For Codex:

```sh
codex plugin marketplace add FooQoo/agent-lamp
codex plugin add agent-lamp@agent-lamp
```

Then start a new session and open the board:

| In Claude Code | What it does |
|---|---|
| `/agent-lamp:board` | Opens the board |
| `/agent-lamp:board qr` | Shows a QR code to open it on an iPad or phone |
| `/agent-lamp:board stop` | Stops it until you open it again |

You can also ask for it in words, such as “open Agent Lamp”; in Codex, that is the way. You do not edit any settings by hand, and the board starts and stops by itself. See [Install and start](docs/guide/getting-started.md), also for the hooks that Codex asks you to trust.

## Put it on an iPad

1. Turn on **Show on home network** in the plugin's settings and start a new session.
2. Run `/agent-lamp:board qr` and scan the code.
3. In Safari, choose **Share** → **Add to Home Screen**.

[iPad, phone, and app](docs/guide/devices.md) has the details.

## Your data stays on your computer

Only names and states reach the board: the chat, the folder, the tool, the kinds of subagents. Prompts, answers, and the contents of commands never do. Nothing is sent to the internet, and other devices see the board only if you turn that on and give them the private link. See [Privacy and safety](docs/guide/privacy.md).

## Develop

```sh
cargo test
pnpm --dir e2e install && pnpm --dir e2e test
```

The [developer guide](docs/dev/index.md) covers the setup and all tests, [how it works](docs/dev/architecture.md), [sending events from your own program](docs/dev/events.md), and [adding another agent](docs/dev/add-an-agent.md). To read the documentation as a site, run `pnpm --dir docs install && pnpm --dir docs dev`.

## License

[MIT](LICENSE). Claude Code is a product of Anthropic and Codex is a product of OpenAI. Agent Lamp is an independent project and is not affiliated with either company.
