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

pub(super) fn page(settings: &Settings, token: &str) -> String {
    let content = if settings.lan {
        let urls: Vec<String> = hosts()
            .iter()
            .map(|host| format!("http://{host}:{}/?k={token}", settings.lan_port()))
            .collect();
        match urls.first().map(|url| (url, QrCode::new(url))) {
            Some((_, Ok(code))) => {
                let image = code.render::<svg::Color>().min_dimensions(360, 360).build();
                let image = image
                    .split_once("?>")
                    .map_or(image.as_str(), |(_, svg)| svg);
                let links: String = urls
                    .iter()
                    .map(|u| format!("<p><code>{u}</code></p>"))
                    .collect();
                format!(
                    "<h1>iPadやスマートフォンで読み取ってください</h1>{image}\
                     <p>同じWi-Fiにつないだ端末で開けます。開けないときは下のURLを試してください。</p>{links}\
                     <p>このURLを知っている人は、ボードを見られます。</p>"
                )
            }
            _ => "<h1>ネットワークにつながっていません</h1>".to_owned(),
        }
    } else {
        "<h1>ほかの端末への表示はオフです</h1>\
         <p>Claude Codeのプラグインの設定で「Show on home network」をオンにし、新しいセッションを始めてください。</p>"
            .to_owned()
    };
    format!(
        "<!DOCTYPE html><html lang=\"ja\"><meta charset=\"utf-8\"><title>Agent Lamp</title>\
         <style>body{{font-family:system-ui,sans-serif;background:#fff;color:#111;text-align:center;\
         padding:4vh 4vw}}svg{{width:min(60vh,90vw);height:auto}}code{{word-break:break-all}}</style>\
         <body>{content}<p><a href=\"/\">ボードを開く</a></p></body></html>"
    )
}
