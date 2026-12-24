# agent-lamp

コーディングエージェントのセッションが止まったことを、離れた画面（Sidecar の iPad など）で知らせるステータス表示。

- 青（暗め）: 作業中 / 黄: 許可や返事を待っている / 緑: 完了
- 止まった直後のセッションを一番大きく表示する。音は鳴らさない
- 焼き付き対策: 黄・緑の明るい塗りは止まってから5分だけ（`?fresh=分` で変更）。その後は暗い背景に色文字へ落とし、大きな枠は新しく止まったものに譲る（消しはしない）。画面全体は2分ごとに少しずつずれる。時計や固定の枠・見出しは置かない
- サーバーは `127.0.0.1:47615` だけで待ち受ける。会話本文・コマンド・ツール入力はアダプタで落とし、サーバーには送らない

## 起動

ログイン時に自動で立ち上がる（launchd、落ちても10秒ほどで再起動）。

```sh
scripts/autostart.sh install    # 自動起動を設定して今すぐ起動
scripts/autostart.sh status     # 動いているか
scripts/autostart.sh stop       # 止める（次のログインでまた立ち上がる）
scripts/autostart.sh start      # 止めたあとに再開
scripts/autostart.sh uninstall  # 自動起動を外す
```

ログは `~/Library/Logs/agent-lamp.log`。Node のバージョンを変えたら `install` をやり直す。自動起動を使わずに手で動かすなら `npm start`。

ブラウザで <http://127.0.0.1:47615/> を開き、ウィンドウを Sidecar の画面へ移して全画面にする（Safari / Chrome で ⌃⌘F）。

偽データで見た目を確認する:

```sh
npm run demo        # 5件のサンプル
npm run demo:loop   # 1件を 作業中→許可待ち→作業中→完了 と5秒ごとに切り替える
npm run demo:clear  # サンプルを消す
```

## iPad で見る（家の Wi-Fi）

Sidecar を使わず、iPad の Safari で直接ボードを開く。Mac の画面が消えていても見られ、Mac がスリープから戻れば自動で再接続する。

```sh
scripts/autostart.sh qr    # Mac に QR を出す → iPad のカメラで読み取る
scripts/autostart.sh url   # URL を表示してクリップボードにコピー（ユニバーサルクリップボードで iPad に貼れる）
```

- Wi-Fi に出すのは見るだけの画面（ポート 47616）。状態の書き込みは Mac の中（127.0.0.1:47615）だけ
- URL の `k=` が合言葉。ないか違えば 403。合言葉は `~/.config/agent-lamp/token`（初回起動時に作成）。変えたいときはこのファイルを消して `scripts/autostart.sh install`
- iPad では Safari の共有メニューから「ホーム画面に追加」すると全画面で開ける。設定 > 画面表示と明るさ > 自動ロック を「しない」に
- 初回、macOS が node の受信接続を許可するか聞いてきたら「許可」
- Wi-Fi に出したくないときは、`scripts/autostart.sh` の plist から `AGENT_LAMP_LAN` を外して `install`

## 止め方

`scripts/autostart.sh stop`（手で `npm start` した場合は Ctrl+C）。サーバーが止まっていても Claude Code には影響しない（hook は裏で動き、送信は1秒で諦めて常に正常終了する）。

## Claude Code の hooks

```sh
scripts/hooks.sh diff        # ~/.claude/settings.json への変更差分を見る
scripts/hooks.sh install     # 追加する（既存の hooks は残す。バックアップ: settings.json.bak-agent-lamp）
scripts/hooks.sh uninstall   # agent-lamp の hooks だけを外す
```

状態の対応:

| hook | 状態 |
|---|---|
| UserPromptSubmit / PreToolUse / PostToolUse / PostToolUseFailure / PermissionDenied | 作業中 |
| PermissionRequest、Notification(permission_prompt) | 許可待ち |
| PreToolUse(AskUserQuestion / ExitPlanMode)、Elicitation、Notification(elicitation_*, agent_needs_input) | 返事待ち |
| StopFailure | エラーで停止（黄） |
| Stop / Interrupt | 完了 / 中断（緑） |
| SessionEnd | 表示から消す |
| SubagentStart / SubagentStop | カードに「サブエージェント N 稼働中（種類）」を出す。サブエージェント内のツール操作はメインの状態を変えない（許可待ちだけはメインを黄色にする） |

大きく出すのはチャットの名前。hook に渡る `session_title`（`/rename` などで付けた名前）を優先し、なければ会話記録（transcript）の末尾 8MB にある `custom-title` / `ai-title` の記録から取る。取れなければフォルダ名を出す。会話記録の形式は公開仕様ではないので、Claude Code の更新で取れなくなったらフォルダ名に戻る。

6時間イベントがないセッションは自動で消える（`AGENT_LAMP_TTL_HOURS` で変更）。

## 他のエージェントを足す

共通の入口に、次の形の JSON（1件または配列）を POST する。

```http
POST http://127.0.0.1:47615/v1/events
Content-Type: application/json

{"source": "codex", "session": "<id>", "project": "<フォルダ名>", "title": "<チャットの名前（省略可）>", "state": "working|waiting|done|ended", "detail": "短い説明", "at": 1798000000000}
```

サブエージェントは `{"source": ..., "session": ..., "subagent": {"id": "<id>", "type": "Explore", "status": "running|stopped"}}` で開始・終了を送る。サブエージェントの中で起きたイベントには `"agent": "<id>"` を付ける。

```text
```

`at` はミリ秒。古い `at` のイベントは無視するので、非同期に届いても順序が崩れない。エージェントごとの変換は `adapters/` に置く。
