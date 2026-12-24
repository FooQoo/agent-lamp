# How it works

```mermaid
flowchart TB
    C["Claude Code"] -- hook --> P["agent-lamp hook"]
    X["Codex"] -- hook --> P
    P -- event --> S["Board server<br/>127.0.0.1:47615"]
    S -- live updates --> M["Browser on the computer"]
    S -- "read-only, with the private link" --> I["iPad or phone<br/>port 47616"]
```

One program does everything: it runs as the hook, as the server, and as the command you call. The page is inside it.

## From a hook to the screen

1. The agent runs `agent-lamp hook --agent <name>` with a JSON payload on standard input.
2. The agent's adapter translates the payload into a common signal, such as *needs permission*. See [Add an agent](./add-an-agent).
3. The hook sends an event to the server. If none runs, it starts one; a lock makes sure that ten hooks at once start only one.
4. The server applies the event to the board and pushes the whole board to every open page (server-sent events).
5. The page draws the cards and sizes their text to the screen.

Hooks run in the background, so events can arrive out of order. Each carries the time at which its hook began, and the board ignores news older than what it knows.

## Rules for the hook

- It never prints and always succeeds, whatever happens.
- It gives up on a server that does not answer.
- Where the agent waits for the hook, as when you interrupt it or close it, the hook does not start a server.

## Layers

A module uses only the layers below it. `tests/module_directions.rs` fails when one does not.

| Layer | Modules |
|---|---|
| Entrances | `cli`, `server`, `agent` (the hook), and their helpers `autostart` and `skills` |
| Domain | `domain`: events and the rules of the board. No input or output, and no clock |
| Foundation | `foundation`: settings, clock, files, the local HTTP client |

## Replacing the server

A newer hook, or a new session with another setting, asks the running server to make room. The server saves its cards, leaves, and the next one takes them over within a second. A hook of an older version never replaces a newer server. Pages reload when the version changes.

## The plugin

The plugin folder holds no program, only what fetches and calls it:

| Part | Purpose |
|---|---|
| `hooks/hooks.json`, `hooks/codex.json` | Which hooks run, for each tool |
| `scripts/` | Download the program, check it, and run it |
| `skills/board/` | A thin entry: it runs `agent-lamp skills`, which prints the instructions, so they always match the program |

Which version to run is not part of the plugin. Each release carries a `release.conf` with its version and checksums. Once a day, a new session fetches it from the newest release, downloads that program, and only then switches to it; if anything fails, the version in use stays.

**The plugin's files should not change.** Codex runs a plugin's hooks only after the user trusted it, and wants that again when any of its files changes. Until then the cards of Codex silently stop. A test fails when a file changes, so that it happens on purpose. Put changes into the program instead: it also prints the text of the skill.

## Hooks on Windows

A hook command has to start the same thing in two kinds of shells: Claude Code uses a Unix shell, or PowerShell on Windows without Git Bash. So each command in `hooks/hooks.json` is one line that both can read:

```sh
":" , ":" -eq "\"; powershell … agent-lamp.ps1 … #"; sh "…/scripts/agent-lamp" …
```

- A Unix shell runs `:`, which does nothing, with four words after it. The last one is the text from `"\"` to `#"`. Then it runs `sh`.
- PowerShell ends the text at `"\"`, compares it, which prints nothing, and runs `powershell`. The rest is a comment.

Codex has a field of its own for Windows, `commandWindows`. `tests/installed_hooks.rs` runs these commands in every shell. `agent-lamp.ps1` does what the shell scripts do; keep both the same. What each hook passes through there uses .NET only, because loading a PowerShell module can take many seconds.
