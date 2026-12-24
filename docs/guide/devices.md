# iPad, phone, and app

<div class="side-by-side">

![The board on an iPad](../images/en/mixed-device.png)

![The board on a phone](../images/en/phone-device.png)

</div>

## Turn on the network board

Other devices can see the board only after you allow it.

1. In Claude Code, run `/plugin configure agent-lamp@agent-lamp` and turn on **Show on home network**.
2. Start a new session.

If you use only Codex, run this instead, then stop and open the board:

```sh
echo 1 > ~/.config/agent-lamp/lan
```

In PowerShell:

```powershell
Set-Content ~/.config/agent-lamp/lan 1
```

## Open it on the device

1. Connect the device to the same Wi-Fi as the computer.
2. Run `/agent-lamp:board qr`. A page with a QR code opens on the computer.
3. Scan the code with the camera and open the link.

The link is private: anyone who has it and is on your network can see the board.

## Keep it on an iPad

1. In Safari, choose **Share** → **Add to Home Screen**. From there it opens full screen.
2. In **Settings** → **Display & Brightness**, set **Auto-Lock** to **Never**, and keep the iPad on its charger.

The icon keeps the private link, so you scan the code only once. When the computer sleeps, the page says that it cannot reach the board, and it connects again by itself.

## Language and brightness

The page uses the language of the device: English or Japanese. You can add these to the address. It already has a `?`, so join them with `&`.

| Add | Effect |
|---|---|
| `lang=en`, `lang=ja` | Chooses the language |
| `fresh=10` | Keeps cards bright for ten minutes instead of five |

## Install it as an app on the computer

Open `http://127.0.0.1:47615/` and install it from your browser's address bar or menu. The app opens even while the board is stopped, and connects when the board is back.
