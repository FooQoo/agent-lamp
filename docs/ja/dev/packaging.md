# リリースの梱包

プラグインとプログラムは一緒に出します。プラグインには、使う版とチェックサムが1つだけ書かれていて、それ以外はダウンロードしません。

## 配布ファイルを作る

1. `Cargo.toml`、`plugins/agent-lamp/.claude-plugin/plugin.json`、`plugins/agent-lamp/.codex-plugin/plugin.json` の版をそろえます。
2. テストを動かします。`Cargo.lock` もここで更新されます。
3. 配布ファイルを作ります。

   ```sh
   scripts/package.sh
   ```

Apple Silicon用とIntel用のファイルが `release-out/` にでき、チェックサムが `plugins/agent-lamp/release.conf` に書かれます。このファイルは、版の変更と一緒にコミットします。

## 公開する

新しいプラグインを配る前に、`release.conf` の `url` の場所に配布ファイルを置きます。まだ公開版がないため、いまの `url` は空です。

::: tip 最初の公開の前に
配布ファイルの公開場所と、プログラムに署名と公証を付けるかを決め、使っているライブラリのライセンス表示をまとめます。
:::

## 公開せずにダウンロードを試す

`AGENT_LAMP_RELEASE_URL` で、取得先を変えられます。このときもチェックサムは照合されます。

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
