# Send events

Any program on the computer can put cards on the board. Post JSON to the local port:

```sh
curl http://127.0.0.1:47615/v1/events \
  -H 'Content-Type: application/json' \
  -d '{"source": "my-agent", "session": "42", "project": "shop", "title": "Fix the checkout page",
       "state": "waiting", "reason": "permission", "detail": "Bash"}'
```

The body is one event or a list of events. The answer is `204` when the board took them and `400` when it could not use one. The `Content-Type` is required.

## Fields

| Field | | Meaning |
|---|---|---|
| `source` | required | Your program. Cards show it when there are several |
| `session` | required | The chat. The same `source` and `session` make the same card |
| `state` | required, unless `subagent` is there | `working`, `waiting`, `done`, or `ended`, which removes the card |
| `project` | | The folder's name |
| `title` | | The chat's name. The board keeps the last one |
| `reason` | | `thinking`, `tool`, `permission`, `reply`, or `interrupted` |
| `detail` | | The tool, for `tool` and `permission` |
| `at` | | When it happened, in Unix milliseconds. Now, if missing |
| `subagent` | | `{"id": "a1", "type": "Explore", "status": "running"}`, later `"stopped"` |
| `agent` | | The subagent the event happened in |

Send names only, never conversation or command text: whoever sees the screen can read it.

## Subagents

An event with `agent` counts as news from that subagent and does not change what the chat itself does. Only a question does: with `"state": "waiting"`, the card turns yellow and names the subagent, until the next event from it.
