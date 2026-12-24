# イベントを送る

パソコンの中のプログラムなら、どれでもボードにカードを出せます。手元のポートにJSONを送ってください。

```sh
curl http://127.0.0.1:47615/v1/events \
  -H 'Content-Type: application/json' \
  -d '{"source": "my-agent", "session": "42", "project": "shop", "title": "決済画面の修正",
       "state": "waiting", "reason": "permission", "detail": "Bash"}'
```

本文は、イベント1つか、イベントの配列です。受け取ると `204`、使えないものがあると `400` を返します。`Content-Type` は必ず付けてください。

## 項目

| 項目 | | 意味 |
|---|---|---|
| `source` | 必須 | あなたのプログラムの名前。ボードに複数あるとき、カードに出る |
| `session` | 必須 | チャット。`source` と `session` が同じなら同じカードになる |
| `state` | `subagent` がなければ必須 | `working`、`waiting`、`done`。`ended` はカードを消す |
| `project` | | フォルダの名前 |
| `title` | | チャットの名前。ボードは最後のものを覚えている |
| `reason` | | `thinking`、`tool`、`permission`、`reply`、`interrupted` |
| `detail` | | `tool` と `permission` のときの、ツールの名前 |
| `at` | | 起きた時刻。Unix時間のミリ秒。なければ今とみなす |
| `subagent` | | `{"id": "a1", "type": "Explore", "status": "running"}`。終わったら `"stopped"` |
| `agent` | | イベントが起きたサブエージェント |

送るのは名前だけにし、会話やコマンドの中身は送らないでください。画面を見た人に読まれます。

## サブエージェント

`agent` の付いたイベントは、そのサブエージェントの知らせとして扱い、チャット自身の状態は変えません。例外は、返事が必要なときです。`"state": "waiting"` を送るとカードが黄色になり、どのサブエージェントかが出ます。同じサブエージェントから次のイベントが届くと、元に戻ります。
