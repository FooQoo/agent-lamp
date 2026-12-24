//! The token of the home-network board, and the page that shows its QR code.

use std::io;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};
use std::path::Path;
use std::process::Command;

use qrcode::QrCode;
use qrcode::render::svg;

use crate::foundation::files;
use crate::foundation::settings::Settings;

pub(super) fn load_or_create_token(data_dir: &Path) -> io::Result<String> {
    let path = data_dir.join("token");
    if let Ok(saved) = std::fs::read_to_string(&path) {
        let saved = saved.trim();
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        if saved.len() >= 16 && saved.chars().all(plain) {
            return Ok(saved.to_owned());
        }
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    files::write(&path, format!("{token}\n").as_bytes())?;
    Ok(token)
}

/// The names other devices can reach this machine by. The Bonjour name comes
/// first: it stays the same when the address changes.
fn hosts() -> Vec<String> {
    let bonjour = Command::new("/usr/sbin/scutil")
        .args(["--get", "LocalHostName"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .map(|name| format!("{name}.local"));
    bonjour
        .into_iter()
        .chain(address().map(|a| a.to_string()))
        .collect()
}

/// The address of the default route. Connecting a UDP socket sends nothing.
fn address() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

struct Words {
    lang: &'static str,
    scan: &'static str,
    same_network: &'static str,
    private: &'static str,
    offline: &'static str,
    off: &'static str,
    how_to_turn_on: &'static str,
    open_board: &'static str,
}

/// The first is used when the browser asks for none of them.
const WORDS: &[Words] = &[
    Words {
        lang: "en",
        scan: "Scan this with your iPad or phone",
        same_network: "The device has to be on the same Wi-Fi. If it does not open, try these links.",
        private: "Anyone who has this link can see the board.",
        offline: "This computer is not on a network",
        off: "Showing the board to other devices is off",
        how_to_turn_on: "Turn on “Show on home network” in the plugin's settings in Claude Code, then start a new session.",
        open_board: "Open the board",
    },
    Words {
        lang: "ja",
        scan: "iPadやスマートフォンで読み取ってください",
        same_network: "同じWi-Fiにつないだ端末で開けます。開けないときは下のURLを試してください。",
        private: "このURLを知っている人は、ボードを見られます。",
        offline: "ネットワークにつながっていません",
        off: "ほかの端末への表示はオフです",
        how_to_turn_on: "Claude Codeのプラグインの設定で「Show on home network」をオンにし、新しいセッションを始めてください。",
        open_board: "ボードを開く",
    },
];

/// `accept` is the browser's Accept-Language; browsers list the preferred one first.
fn words(accept: &str) -> &'static Words {
    accept
        .split(',')
        .filter_map(|entry| entry.trim().split(['-', ';']).next())
        .find_map(|lang| WORDS.iter().find(|w| w.lang.eq_ignore_ascii_case(lang)))
        .unwrap_or(&WORDS[0])
}

pub(super) fn page(settings: &Settings, token: &str, accept_language: &str) -> String {
    let w = words(accept_language);
    let urls: Vec<String> = hosts()
        .iter()
        .map(|host| format!("http://{host}:{}/?k={token}", settings.lan_port()))
        .collect();
    let content = match urls.first().map(QrCode::new) {
        _ if !settings.lan => format!("<h1>{}</h1><p>{}</p>", w.off, w.how_to_turn_on),
        Some(Ok(code)) => {
            let image = code.render::<svg::Color>().min_dimensions(360, 360).build();
            let image = image
                .split_once("?>")
                .map_or(image.as_str(), |(_, svg)| svg);
            let links: String = urls
                .iter()
                .map(|u| format!("<p><code>{u}</code></p>"))
                .collect();
            format!(
                "<h1>{}</h1>{image}<p>{}</p>{links}<p>{}</p>",
                w.scan, w.same_network, w.private
            )
        }
        _ => format!("<h1>{}</h1>", w.offline),
    };
    format!(
        "<!DOCTYPE html><html lang=\"{}\"><meta charset=\"utf-8\"><title>Agent Lamp</title>\
         <style>body{{font-family:system-ui,sans-serif;background:#fff;color:#111;text-align:center;\
         padding:4vh 4vw}}svg{{width:min(60vh,90vw);height:auto}}code{{word-break:break-all}}</style>\
         <body>{content}<p><a href=\"/\">{}</a></p></body></html>",
        w.lang, w.open_board
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_language_we_have_is_used() {
        assert_eq!(words("fr-FR, ja-JP;q=0.9, en;q=0.8").lang, "ja");
        assert_eq!(words("en-US,ja;q=0.5").lang, "en");
        assert_eq!(words("").lang, "en");
    }

    fn settings(lan: bool) -> Settings {
        Settings {
            port: 4000,
            lan,
            data_dir: "/nonexistent".into(),
        }
    }

    #[test]
    fn a_token_is_made_once_and_bad_ones_are_replaced() {
        let dir = std::env::temp_dir().join(format!("agent-lamp-token-{}", std::process::id()));
        let first = load_or_create_token(&dir).unwrap();
        assert_eq!(first.len(), 32);
        assert_eq!(load_or_create_token(&dir).unwrap(), first);
        let kept = "AbC_-0123456789x";
        std::fs::write(dir.join("token"), format!("{kept}\n")).unwrap();
        assert_eq!(load_or_create_token(&dir).unwrap(), kept);
        for bad in ["short", "", "0123456789abcdef&x=<script>"] {
            std::fs::write(dir.join("token"), bad).unwrap();
            assert_ne!(load_or_create_token(&dir).unwrap(), bad);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_token_is_not_shown_while_the_network_board_is_off() {
        let page = page(&settings(false), "sixteen-letters!", "ja");
        assert!(!page.contains("sixteen-letters!") && !page.contains("<svg"));
        assert!(page.contains("lang=\"ja\""));
    }
}
