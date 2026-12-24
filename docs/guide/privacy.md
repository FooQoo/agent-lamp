# Privacy and safety

## What the board receives

| Reaches the board | Never leaves the hook |
|---|---|
| The chat's name, or its folder's name | Your prompts and the agent's answers |
| The state, and the name of the tool in use | Commands, file contents, and other tool input and output |
| The kinds of the subagents that run | What the subagents were asked to do |

A chat's name can say what you work on. Keep that in mind when others can see the screen.

## Where it goes

The board runs on your computer and keeps its cards in memory. Only while a new version takes over do they pass through a file, which is deleted at once. Nothing is sent to the internet. The only connection to the outside is to GitHub: once a day, a new session looks for a newer release of the program and downloads it. Nothing about you or your chats is part of that.

A download is used only if it matches the checksum of its release. That catches a broken or exchanged file, but not a release made by someone who took over the repository.

## Who can see the board

- **On this computer**: the board answers only on `127.0.0.1`. Only programs on this computer can send it events.
- **On your network**: nobody, until you turn it on. Then a device needs the private link. It can only look: it cannot send events or stop the board.

The network board uses plain HTTP, so someone who can listen to the traffic on your network could read it, link included. Turn it on only on a network you trust, not in a café or an office with guests.

## Make a new private link

If the link got into the wrong hands, stop the board, delete the token, and open the board again. The old link stops working on all devices.

```sh
rm ~/.config/agent-lamp/token
```

Then scan the new QR code on each device.
