# Claude Code and Codex

You can install the plugin in one of the tools or in both. They share one board, one program, and one set of settings.

When chats of both tools are on the board, each card says which tool it belongs to.

![Cards of Claude Code and Codex side by side](../images/en/two-tools.png)

## A card means the same for both

The board shows only what both tools can tell. Claude Code knows more, such as whether it asks a question or wants a plan approved. The board calls all of that **Needs your reply**, so that you do not have to remember which tool says what.

| | Claude Code | Codex |
|---|---|---|
| At work, and with which tool | Yes | Yes |
| Waits for permission | Yes | Yes |
| Needs your reply | Yes | Yes |
| Done, or interrupted | Yes | Yes |
| Running subagents | Yes | Yes |
| The chat's name | Yes | Yes |
| Stopped by an error | Yes, as **Needs your reply** | **No**: the card keeps saying it is at work |

## Permissions

The card stays yellow until the tool you allowed has finished, because neither tool says when you answered.

In Codex, a reviewer of its own can decide for you, and often does by default (`approvals_reviewer = "auto_review"`). The card then stays at work: nobody waits for you. Rules of an administrator can still ask you; the board cannot tell those apart.

## Differences in use

| | Claude Code | Codex |
|---|---|---|
| Open the board | `/agent-lamp:board`, or ask for it | Ask for it: “open Agent Lamp” |
| After installing or updating | Start a new session | Also trust the hooks with `/hooks` |
| Turn on the network board | In the plugin's settings | With a file, see [Turn on the network board](./devices#turn-on-the-network-board) |
