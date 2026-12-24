# インストールと起動

macOS 11以降、Windows 10以降、LinuxのClaude CodeかCodexで使えます。IntelやAMDでも、ARMでも動きます。Node.js、Rust、Homebrewは要りません。

## Claude Code

1. ターミナルで、配布元を登録してプラグインを入れます。

   ```sh
   claude plugin marketplace add FooQoo/agent-lamp
   claude plugin install agent-lamp@agent-lamp
   ```

2. 新しいセッションを始めるか、開いているセッションで `/reload-plugins` を実行します。
3. `/agent-lamp:board` を実行すると、ボードが開きます。

「Agent Lampを開いて」と頼んでも開きます。

## Codex

1. ターミナルで、配布元を登録してプラグインを入れます。

   ```sh
   codex plugin marketplace add FooQoo/agent-lamp
   codex plugin add agent-lamp@agent-lamp
   ```

2. Codexで `/hooks` を実行し、Agent Lampのhookを信頼します。Codexは、信頼したプラグインのhookだけを動かします。Codexはプラグインを自動で更新し、更新のたびにもう一度信頼を求めます。
3. 「Agent Lampを開いて」と頼みます。

## 最初のセッションで起きること

お使いのパソコンに合うプログラムを裏でダウンロードし、プラグインに書かれたチェックサムと照合します。合わないものは使いません。セッションを待たせることはなく、プログラムの準備ができるとカードが出始めます。

そのあとは、セッションが動くとボードが自動で立ち上がります。カードも開いている画面もない状態が30分続くと、止まります。

## 画面に出したままにする

2台目の画面に出すときは、ブラウザのウィンドウを移して <kbd>⌃⌘F</kbd>（WindowsとLinuxは <kbd>F11</kbd>）で全画面にします。ほかの端末に出す方法は[iPad・スマートフォン・アプリ](./devices)を見てください。

## 更新する

```sh
claude plugin marketplace update agent-lamp
claude plugin update agent-lamp@agent-lamp
```

Codexでは次のようにします。

```sh
codex plugin marketplace upgrade agent-lamp
codex plugin add agent-lamp@agent-lamp
```

次に始めた新しいセッションで、動いているボードが新しい版に替わります。カードは引き継がれ、開いている画面も自動で読み直されます。

## アンインストールする

1. `/agent-lamp:board stop` でボードを止めます。
2. プラグインを外します。`claude plugin uninstall agent-lamp@agent-lamp`、`codex plugin remove agent-lamp@agent-lamp`
3. `~/.config/agent-lamp` を削除します。プログラム、専用リンクの合言葉、ログは、両方のツールで共有しているためここにあります。
