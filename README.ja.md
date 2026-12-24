<div align="center">

<img src="docs/public/logo.svg" alt="Agent Lampのロゴ。緑の一筆書きで描いた蛍で、お腹に光のしずくがある" width="112">

# Agent Lamp

**あなたを待っているエージェントが、離れていても分かる。**

Agent Lampは、iPadや2台目の画面に出しておくボードです。Claude CodeとCodexのどのセッションが作業中で、どれがあなたを待っていて、どれが終わったかが分かります。出したままにして、明るくなるまで別のことをしていられます。

[English](README.md) · [サイト](https://fooqoo.github.io/agent-lamp/ja/) · [使い方](docs/ja/guide/index.md) · [開発者向け](docs/ja/dev/index.md) · [ライセンス](LICENSE)

![ローカル完結](https://img.shields.io/badge/data-local%20only-0b7a3b)
![Claude CodeとCodex](https://img.shields.io/badge/agents-Claude%20Code%20%7C%20Codex-0b7a3b)
![macOS、Windows、Linux](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-0b7a3b)

<img src="docs/images/ja/mixed-device.png" alt="iPadに出したボード。完了した緑のカードが2枚、待っている暗めのカードが1枚、作業中の暗い青のカードが3枚" width="820">

</div>

## Agent Lampとは

エージェントは、しばらく一人で作業を進めたあと、コマンドの許可や質問への返事で、あなたを必要とします。そのウィンドウを見ていなければ、エージェントは待ったままで、仕事も止まります。

Agent Lampは、すべてのセッションを、いまいる場所から見える画面に並べます。

- **黄**は、あなたを待っています。ツールの許可か、返事が必要です。
- **緑**は、完了しました。
- **暗い青**は、作業中です。使っているツールと、動いているサブエージェントも出ます。

カードは画面いっぱいに広がり、止まったばかりのチャットが一番大きく出ます。明るいカードは5分たつと暗くなるので、画面は落ち着いたままで、焼き付きも防げます。音は鳴りません。カードの細かい見方は[ボードの見方](docs/ja/guide/board.md)にあります。

<table>
<tr>
<td><img src="docs/images/ja/working.png" alt="作業中のチャットが3つ、暗い青で出ている"></td>
<td><img src="docs/images/ja/done.png" alt="完了したチャットが、画面全体に緑で出ている"></td>
<td><img src="docs/images/ja/many.png" alt="1つの画面にチャットが12個並んでいる"></td>
</tr>
<tr>
<td align="center">作業中</td>
<td align="center">完了</td>
<td align="center">12個を同時に</td>
</tr>
</table>

## インストール

Agent Lampは、macOS、Windows、Linuxで動く、Claude CodeとCodexのプラグインです。ターミナルから入れます。Claude Codeでは、次の2つを実行します。

```sh
claude plugin marketplace add FooQoo/agent-lamp
claude plugin install agent-lamp@agent-lamp
```

Codexでは、次の2つを実行します。

```sh
codex plugin marketplace add FooQoo/agent-lamp
codex plugin add agent-lamp@agent-lamp
```

入れてから新しいセッションを始め、ボードを開きます。

| Claude Codeで | 動き |
|---|---|
| `/agent-lamp:board` | ボードを開く |
| `/agent-lamp:board qr` | iPadやスマートフォンで開くためのQRコードを出す |
| `/agent-lamp:board stop` | 次に開くまでボードを止める |

「Agent Lampを開いて」のように、言葉でも頼めます。Codexではこの方法を使います。設定ファイルを手で編集する必要はなく、ボードは自動で立ち上がり、自動で止まります。Codexで必要なhookの信頼も含めて、詳しくは[インストールと起動](docs/ja/guide/getting-started.md)を見てください。

## iPadに出す

1. プラグインの設定で **Show on home network** をオンにし、新しいセッションを始めます。
2. `/agent-lamp:board qr` を実行し、QRコードを読み取ります。
3. Safariで **共有** → **ホーム画面に追加** を選びます。

詳しくは[iPad・スマートフォン・アプリ](docs/ja/guide/devices.md)にあります。

## データはパソコンの外に出ません

ボードに届くのは、チャット、フォルダ、ツールの名前、サブエージェントの種類、そして状態だけです。会話やコマンドの中身は届きません。インターネットには何も送らず、ほかの端末から見られるのは、あなたが設定をオンにして専用リンクを渡したときだけです。詳しくは[プライバシーと安全](docs/ja/guide/privacy.md)にあります。

## 開発

```sh
cargo test
pnpm --dir e2e install && pnpm --dir e2e test
```

[開発者向けのドキュメント](docs/ja/dev/index.md)に、準備とテスト、[仕組み](docs/ja/dev/architecture.md)、[自分のプログラムからイベントを送る方法](docs/ja/dev/events.md)、[エージェントの足し方](docs/ja/dev/add-an-agent.md)があります。サイトとして読むには、`pnpm --dir docs install && pnpm --dir docs dev` を実行します。

## ライセンス

[MIT](LICENSE)です。Claude CodeはAnthropic、CodexはOpenAIの製品です。Agent Lampは独立したプロジェクトで、どちらの会社とも関係はありません。
