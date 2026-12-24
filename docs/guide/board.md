# Reading the board

Each card is one chat. The large text is the chat's name, or its folder while it has no name.

## Colors

| Color | The chat | The small line says |
|---|---|---|
| <span class="swatch waiting"></span>Yellow | waits for you | `Allow Bash?` when it wants to use a tool, `Needs your reply` for anything else |
| <span class="swatch done"></span>Green | is done | `Interrupted` if you stopped it |
| <span class="swatch working"></span>Dark blue | is at work | the tool it uses, or `Thinking`, and the subagents that are running |

![A chat that waits for permission fills the screen in yellow](../images/en/waiting.png)

A subagent that needs your permission turns its chat yellow too, and the card names it: `Plan: Allow Write?`.

## Size and order

The cards share the whole screen. The chat that stopped within the last five minutes is the largest; chats that wait come before chats that are done. Chats at work are smaller, at the bottom.

![Twelve cards on one screen](../images/en/many.png)

## Times

- **1m ago**: how long ago the chat stopped.
- **Total 26m**: the time since you made the request, including the time it waited. It stands still once the chat is done.

## Cards that turn dark

A stopped card is bright for five minutes. Then it keeps its color in the text only, on a dark background. It stays until the chat goes on, so you can still find it.

![Dimmed cards of chats that stopped a while ago](../images/en/dimmed.png)

This also protects the screen from burn-in. For the same reason, the whole board moves a little every two minutes.

## Hide a card

Press the **×** in the corner. The card is hidden on this device only, until the chat's state changes. A chat that needs you therefore always comes back. To see hidden cards again, press **Show 1 hidden** at the bottom left.

Pressed the wrong one? Slide your finger off the × before you let go.

## When cards leave

- When the session ends.
- One hour after the last news from a chat that is done.
- Six hours after the last news from any other chat.
- When you stop the board or restart the computer. The board keeps no cards for later.
