# Add an agent

Every agent speaks its own hook language. An adapter translates it into signals that are the same for all, and everything after that is shared: the event, the rules, the page, and what stays private.

## The contract

An adapter implements the `Agent` trait in `src/agent/contract.rs`:

```rust
trait Agent: Sync {
    fn name(&self) -> &'static str;                         // `hook --agent <name>`
    fn source(&self) -> &'static str;                       // what cards call it
    fn read(&self, payload: &Value) -> Option<Reading>;     // one payload → one signal
    fn title(&self, payload: &Value) -> Option<String>;     // the chat's name
}
```

A `Reading` names the chat, its folder, the subagent if there is one, and one signal:

| Signal | When |
|---|---|
| `Opened`, `Closed` | The chat begins or ends |
| `Asked` | The person sends a request |
| `Thinking`, `UsesTool` | At work |
| `NeedsPermission` | Waits for you to allow a tool |
| `NeedsReply` | Waits for anything else from you |
| `Finished`, `Interrupted` | The turn is over |
| `SubagentStarted`, `SubagentStopped` | A subagent begins or ends |

A `Reading` has no place for prompts, answers, or commands, so an adapter cannot send them by accident.

**A signal belongs in the contract only if every agent can tell it.** That is what makes cards mean the same. An agent that knows more picks the nearest signal: a plan that waits for approval is `NeedsReply`.

## Steps

1. Write `src/agent/<name>.rs`. If the agent uses the payload format of Claude Code, as Codex does, start from `shared::signal` and handle only what differs.
2. List it in `ALL` in `src/agent/mod.rs`.
3. Give the contract test in the same file a sample of each signal. The test checks that the agent gives every signal with the same meaning, leaks nothing, and does not start a server where the agent waits.
4. Add its hooks and manifest to `plugins/agent-lamp/`, with a command that also works on Windows (see [Hooks on Windows](./architecture#hooks-on-windows)) and a test of it in `tests/installed_hooks.rs`, and its name for cards to `SOURCE` in `web/board.js`.
5. Try it with the real agent. Allow a tool, refuse one, answer a question, interrupt it, and start a subagent, and watch the board.

## When an agent cannot tell something

Look closely at one signal: `NeedsPermission`. Without it, a chat that waits for you looks as if it were at work, which is worse than no card at all. Do not add an agent that cannot tell it.
