# リリースの梱包

公開するのは、プログラムの新しい版です。プラグインが1日1回自分で取りに行くので、使う人は何もしなくて済みます。プラグインには別の版があり、公開のたびには変わりません。

## 公開する

GitHubで **Release** のワークフローを動かします。ターミナルからも動かせます。

```sh
gh workflow run release.yml -f raise=patch
```

すべてのテストを通し、版を上げ（`patch`、`minor`、`major`）、6種類（macOS、Windows、Linuxの、それぞれx86_64とARM）の配布ファイルを作り、それで一度インストールしてから公開します。最後に、公開したものを6つの環境すべてに入れて確かめます。`-f publish=false` を付けると、公開せずに配布ファイルだけを作ります。できたファイルは実行結果のページにあります。

配布ファイルには、使っているライブラリのライセンスも入ります。ライセンスが見つからないときや、プログラムにビルドした人のホームフォルダの名前が入っているときは、途中で止まります。

プログラムに開発者証明書の署名は付けていません。プラグインが自分で取得してチェックサムを照合するので、macOSにもWindowsにも止められません。ブラウザでダウンロードしたものは、最初に止められます。

## 手元で作る

```sh
scripts/raise-version.sh patch
scripts/build.sh aarch64-apple-darwin # 種類ごとに
scripts/pin.sh
```

1つ目で、版が上がります。2つ目で、配布ファイルが `release-out/` にできます。MacではmacOS用とLinux用、WindowsではGit Bashから動かしてWindows用を作れます。3つ目で、チェックサムを書いた `release-out/release.conf` ができます。公開のときはワークフローが版を上げるので、上げた版はコミットしません。

## プラグインを変える

できるだけ避けてください。Codexを使う人が全員、もう一度信頼することになります（[プラグイン](./architecture#プラグイン)）。それでも変えるときは、2つの `plugin.json` の版を上げます。Claude Codeはこの版を見て更新を出します。失敗するテストに、新しい版とハッシュを書いてください。`main` にpushすると公開されます。

## 公開せずにダウンロードを試す

`AGENT_LAMP_RELEASE_URL` で、取得先を変えられます。このときもチェックサムは照合されます。

```sh
AGENT_LAMP_RELEASE_URL="file://$PWD/release-out" sh plugins/agent-lamp/scripts/agent-lamp --version
```
