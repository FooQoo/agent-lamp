# Set up and test

You need Rust 1.96 or later, on macOS, Windows, or Linux. Node.js 24 and pnpm are for the page's tests, the end-to-end tests, and this site. On Windows, run the commands here in Git Bash.

## Run it from the repository

Use your own build with a home and a port of its own, so that it does not touch the board you use:

```sh
cargo build
AGENT_LAMP_BIN="$PWD/target/debug/agent-lamp" AGENT_LAMP_HOME=/tmp/agent-lamp AGENT_LAMP_PORT=48615 \
  claude --plugin-dir plugins/agent-lamp
```

To see the page without an agent, show the sample cards:

```sh
export AGENT_LAMP_HOME=/tmp/agent-lamp AGENT_LAMP_PORT=48615
target/debug/agent-lamp demo
target/debug/agent-lamp open
```

The page in `web/` is part of the program: build again and restart the board after you change it.

## Tests

| Command | What it checks |
|---|---|
| `cargo test` | The rules of the board, the hooks, the server, and the plugin's scripts |
| `cargo clippy --all-targets -- -D warnings` | Lints |
| `node --test web/test/*.mjs` | The logic of the page |
| `pnpm --dir e2e install`, then `pnpm --dir e2e test` | From the hook command to the screen, in Chromium and in WebKit as an iPad |
| `claude plugin validate plugins/agent-lamp` | The plugin |
| `pnpm --dir docs install`, then `pnpm --dir docs test` and `pnpm --dir docs build` | This site: both languages have the same pages, and no link is dead |

Every end-to-end test starts a board of its own and feeds it through the real hook command, so tests run side by side. Do not wait for a fixed time in them: wait for what the page shows, and move its clock with `page.clock`.

GitHub runs all of these on every push and pull request: the Rust tests on macOS, Windows, and Linux, each on x86_64 and ARM, and the end-to-end tests on macOS and Linux. `tests/installed_hooks.rs` runs the plugin's hooks in every shell that an agent may use.

## Pictures

```sh
pnpm --dir e2e capture
```

takes all pictures in `docs/images/` again, in both languages. The chats in them are invented; they are in `e2e/capture/scenes.ts`.

## Texts

- Code, comments, and commit messages are in English.
- The READMEs and this site exist in English and Japanese. Change both together.
- The words on the board are in `WORDS` in `web/board.js`, those of the QR page in `src/server/pairing.rs`. To add a language, add it in both.
