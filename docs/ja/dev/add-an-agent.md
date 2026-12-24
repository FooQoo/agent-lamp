# エージェントを足す

hookの形式は、エージェントごとに違います。変換の部分がそれを共通の合図に訳し、そのあとはすべて共通です。イベント、ルール、画面、外に出さないものの扱いも同じになります。

## 約束

変換は、`src/agent/contract.rs` の `Agent` トレイトを実装します。

```rust
trait Agent: Sync {
    fn name(&self) -> &'static str;                         // `hook --agent <名前>`
    fn source(&self) -> &'static str;                       // カードでの呼び名
    fn read(&self, payload: &Value) -> Option<Reading>;     // 1つの入力 → 1つの合図
    fn title(&self, payload: &Value) -> Option<String>;     // チャットの名前
}
```

`Reading` には、チャット、フォルダ、あればサブエージェント、そして合図を1つ入れます。

| 合図 | いつ |
|---|---|
| `Opened`、`Closed` | チャットが始まった、終わった |
| `Asked` | 人が依頼を送った |
| `Thinking`、`UsesTool` | 作業中 |
| `NeedsPermission` | ツールの許可を待っている |
| `NeedsReply` | それ以外のことで、あなたを待っている |
| `Finished`、`Interrupted` | ターンが終わった |
| `SubagentStarted`、`SubagentStopped` | サブエージェントが始まった、終わった |

`Reading` には依頼、返事、コマンドを入れる場所がありません。そのため、変換が誤ってそれらを送ることはありません。

**合図に加えてよいのは、すべてのエージェントが伝えられるものだけです。** だから、どのカードも同じ意味になります。もっと細かく分かるエージェントは、一番近い合図を選びます。たとえば計画の承認待ちは `NeedsReply` です。

## 手順

1. `src/agent/<名前>.rs` を書きます。CodexのようにClaude Codeと同じ形式なら、`shared::signal` から始めて、違うところだけを書きます。
2. `src/agent/mod.rs` の `ALL` に加えます。
3. 同じファイルの共通テストに、合図ごとの見本を渡します。すべての合図が同じ意味で出ること、中身が漏れないこと、エージェントが待つ場面でサーバーを起動しないことを確かめます。
4. hookの設定とマニフェストを `plugins/agent-lamp/` に、カードでの名前を `web/board.js` の `SOURCE` に足します。hookのコマンドはWindowsでも動くように書き（[Windowsでのhook](./architecture#windowsでのhook)）、`tests/installed_hooks.rs` にテストを足します。
5. 本物のエージェントで試します。ツールを許可する、断る、質問に答える、中断する、サブエージェントを動かす、のそれぞれでボードを見てください。

## 伝えられないことがあるとき

特に大事なのは `NeedsPermission` です。これがないと、あなたを待っているチャットが作業中に見えます。カードがないより悪いので、許可待ちを伝えられないエージェントは足さないでください。
