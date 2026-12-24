# リリースの梱包

プラグインとプログラムは一緒に出します。プラグインには、使う版とチェックサムが1つだけ書かれていて、それ以外はダウンロードしません。

## 公開する

GitHubで **Release** のワークフローを動かします。ターミナルからも動かせます。

```sh
gh workflow run release.yml -f raise=patch
```

すべてのテストを通し、版を上げ（`patch`、`minor`、`major`）、6種類（macOS、Windows、Linuxの、それぞれx86_64とARM）の配布ファイルを作り、それで一度インストールしてから公開します。新しいプラグインは `main` から配られ、すぐに配布ファイルを取りに行くので、配布ファイルを先に、`main` を後に出します。最後に、公開したものを6つの環境すべてに入れて確かめます。`-f publish=false` を付けると、公開せずに配布ファイルだけを作ります。できたファイルは実行結果のページにあります。

公開するとプラグインのファイルが変わるため、Codexを使う人は全員、hookをもう一度信頼することになります。変更はまとめて公開してください。

配布ファイルには、使っているライブラリのライセンスも入ります。ライセンスが見つからないときや、プログラムにビルドした人のホームフォルダの名前が入っているときは、途中で止まります。

プログラムに開発者証明書の署名は付けていません。プラグインが自分で取得してチェックサムを照合するので、macOSにもWindowsにも止められません。ブラウザでダウンロードしたものは、最初に止められます。

## 手元で作る

```sh
scripts/raise-version.sh patch
scripts/build.sh aarch64-apple-darwin # 種類ごとに
scripts/pin.sh
```

1つ目で、すべてのファイルの版が上がります。2つ目で、配布ファイルが `release-out/` にできます。MacではmacOS用とLinux用、WindowsではGit Bashから動かしてWindows用を作れます。3つ目で、取得先とチェックサムが `plugins/agent-lamp/release.conf` に書かれます。公開のときは同じことをワークフローが行うので、これらはコミットしません。

## 公開せずにダウンロードを試す

`AGENT_LAMP_RELEASE_URL` で、取得先を変えられます。このときもチェックサムは照合されます。

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
