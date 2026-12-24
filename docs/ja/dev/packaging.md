# リリースの梱包

プラグインとプログラムは一緒に出します。プラグインには、使う版とチェックサムが1つだけ書かれていて、それ以外はダウンロードしません。

## 配布ファイルを作る

1. `Cargo.toml`、`plugins/agent-lamp/.claude-plugin/plugin.json`、`plugins/agent-lamp/.codex-plugin/plugin.json` の版をそろえます。
2. テストを動かします。`Cargo.lock` もここで更新されます。
3. 配布ファイルを作ります。

   ```sh
   scripts/package.sh
   ```

Apple Silicon用とIntel用のファイルが `release-out/` にでき、取得先とチェックサムが `plugins/agent-lamp/release.conf` に書かれます。配布ファイルには、使っているライブラリのライセンスも入ります。ライセンスが見つからないときや、プログラムに自分のホームフォルダの名前が入っているときは、途中で止まります。このファイルは、版の変更と一緒にコミットします。

## 公開する

配布ファイルは、`main` より先に公開します。新しいプラグインは `main` から配られ、すぐに配布ファイルを取りに行くためです。

```sh
git commit -am "chore: release 0.9.3" && git tag v0.9.3 && git push origin v0.9.3
gh release create v0.9.3 --verify-tag release-out/*
git push origin main
```

プログラムに開発者証明書の署名は付けていません。プラグインは `curl` で取得してチェックサムを照合するので、macOSに止められません。ブラウザでダウンロードしたものは、最初に止められます。

## 公開せずにダウンロードを試す

`AGENT_LAMP_RELEASE_URL` で、取得先を変えられます。このときもチェックサムは照合されます。

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
