# 開発環境とテスト

macOS、Windows、Linuxのどれかと、Rust 1.96以降が必要です。Node.js 24とpnpmは、画面のテスト、E2Eテスト、このサイトに使います。Windowsでは、ここにあるコマンドをGit Bashで実行してください。

## リポジトリから動かす

自分でビルドしたものを、専用の置き場所とポートで動かします。ふだん使っているボードには影響しません。

```sh
cargo build
AGENT_LAMP_BIN="$PWD/target/debug/agent-lamp" AGENT_LAMP_HOME=/tmp/agent-lamp AGENT_LAMP_PORT=48615 \
  claude --plugin-dir plugins/agent-lamp
```

エージェントを動かさずに画面を見るには、見本のカードを出します。

```sh
export AGENT_LAMP_HOME=/tmp/agent-lamp AGENT_LAMP_PORT=48615
target/debug/agent-lamp demo
target/debug/agent-lamp open
```

`web/` の画面はプログラムに埋め込まれます。変えたらビルドし直し、ボードを起動し直してください。

## テスト

| コマンド | 確かめること |
|---|---|
| `cargo test` | ボードのルール、hook、サーバー、プラグインのスクリプト |
| `cargo clippy --all-targets -- -D warnings` | 静的な検査 |
| `node --test web/test/*.mjs` | 画面のロジック |
| `pnpm --dir e2e install` のあと `pnpm --dir e2e test` | hookのコマンドから画面まで。ChromiumとiPadのWebKitで動かす |
| `claude plugin validate plugins/agent-lamp` | プラグイン |
| `pnpm --dir docs install` のあと `pnpm --dir docs test` と `pnpm --dir docs build` | このサイト。日英でページがそろっていることと、リンク切れがないこと |

E2Eテストは、テストごとに専用のボードを立て、本物のhookコマンドを通して状態を送ります。そのため並行して動かせます。決まった秒数を待つ書き方はしないでください。画面に出るものを待ち、時計は `page.clock` で進めます。

pushとPull RequestのたびにGitHubでも動きます。RustのテストはmacOS、Windows、Linuxのそれぞれx86_64とARMで、E2EテストはmacOSとLinuxで動かします。`tests/installed_hooks.rs` は、エージェントが使いうるすべてのシェルで、プラグインのhookを動かします。

## 画像

```sh
pnpm --dir e2e capture
```

`docs/images/` の画像を、日英ともすべて撮り直します。写っているチャットは架空のもので、`e2e/capture/scenes.ts` にあります。

## 文章

- コード、コメント、コミットメッセージは英語で書きます。
- READMEとこのサイトは日英の両方があります。変えるときは両方を直してください。
- ボードの文言は `web/board.js` の `WORDS`、QRコードのページの文言は `src/server/pairing.rs` にあります。言語を足すときは両方に足します。
