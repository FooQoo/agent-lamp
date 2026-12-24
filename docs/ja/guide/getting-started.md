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

2. Codexで `/hooks` を実行し、Agent Lampのhookを信頼します。Codexは、信頼したプラグインのhookだけを動かします。プラグインのファイルが変わるともう一度聞かれますが、めったに変わりません。
3. 「Agent Lampを開いて」と頼みます。

## 最初のセッションで起きること

お使いのパソコンに合うプログラムを裏でダウンロードし、その版のチェックサムと照合します。合わないものは使いません。セッションを待たせることはなく、プログラムの準備ができるとカードが出始めます。

そのあとは、セッションが動くとボードが自動で立ち上がります。カードも開いている画面もない状態が30分続くと、止まります。

## 画面に出したままにする

2台目の画面に出すときは、ブラウザのウィンドウを移して <kbd>⌃⌘F</kbd>（WindowsとLinuxは <kbd>F11</kbd>）で全画面にします。ほかの端末に出す方法は[iPad・スマートフォン・アプリ](./devices)を見てください。

## 更新する

プログラムは自動で更新されます。1日1回、新しいセッションを始めたときに新しい版を探します。ボードは入れ替わり、カードは引き継がれ、開いている画面も自動で読み直されます。

外側のプラグインは、めったに変わりません。こちらも更新するときは、次を実行します。

```sh
claude plugin marketplace update agent-lamp
claude plugin update agent-lamp@agent-lamp
```

Codexでは次のようにします。

```sh
codex plugin marketplace upgrade agent-lamp
codex plugin add agent-lamp@agent-lamp
```

Codexは、これを自動で行うことがあります。プラグインが更新されたら、`/hooks` でもう一度hookを信頼してください。

## アンインストールする

1. `/agent-lamp:board stop` でボードを止めます。
2. プラグインを外します。`claude plugin uninstall agent-lamp@agent-lamp`、`codex plugin remove agent-lamp@agent-lamp`
3. `~/.config/agent-lamp` を削除します。プログラム、専用リンクの合言葉、ログは、両方のツールで共有しているためここにあります。
