# リリースの梱包

プラグインとプログラムは一緒に出します。プラグインには、使う版とチェックサムが1つだけ書かれていて、それ以外はダウンロードしません。

## 公開する

GitHubで **Release** のワークフローを動かします。ターミナルからも動かせます。

```sh
gh workflow run release.yml -f raise=patch
```

すべてのテストを通し、版を上げ（`patch`、`minor`、`major`）、Apple Silicon用とIntel用の配布ファイルを作り、それで一度インストールしてから公開します。新しいプラグインは `main` から配られ、すぐに配布ファイルを取りに行くため、`main` の更新は最後です。`-f publish=false` を付けると、公開せずに配布ファイルだけを作ります。できたファイルは実行結果のページにあります。

配布ファイルには、使っているライブラリのライセンスも入ります。ライセンスが見つからないときや、プログラムにビルドした人のホームフォルダの名前が入っているときは、途中で止まります。

プログラムに開発者証明書の署名は付けていません。プラグインは `curl` で取得してチェックサムを照合するので、macOSに止められません。ブラウザでダウンロードしたものは、最初に止められます。

## 手元のMacで作る

```sh
scripts/raise-version.sh patch
scripts/package.sh
```

1つ目で、すべてのファイルの版が上がります。2つ目で、配布ファイルが `release-out/` にでき、取得先とチェックサムが `plugins/agent-lamp/release.conf` に書かれます。公開のときは同じことをワークフローが行うので、これらはコミットしません。

## 公開せずにダウンロードを試す

`AGENT_LAMP_RELEASE_URL` で、取得先を変えられます。このときもチェックサムは照合されます。

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
