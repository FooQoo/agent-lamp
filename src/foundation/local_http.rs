//! A tiny HTTP client for the local server. Hooks use it, so it has no runtime
//! and gives up quickly.

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_millis(700);

#[derive(Debug, PartialEq, Eq)]
pub enum Reply {
    Status(u16),
    /// Nothing listens on the port.
    NotRunning,
    /// Something is there but did not answer in time.
    NoAnswer,
}

pub fn accepts(port: u16) -> bool {
    connect(port).is_ok()
}

fn connect(port: u16) -> std::io::Result<TcpStream> {
    TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, port)), TIMEOUT)
}

pub fn post(port: u16, path: &str, headers: &[(&str, &str)], body: &str) -> Reply {
    let mut stream = match connect(port) {
        Ok(stream) => stream,
        Err(e) if e.kind() == ErrorKind::ConnectionRefused => return Reply::NotRunning,
        Err(_) => return Reply::NoAnswer,
    };
    let _ = stream.set_read_timeout(Some(TIMEOUT));
    let _ = stream.set_write_timeout(Some(TIMEOUT));
    let extra: String = headers
        .iter()
        .map(|(k, v)| format!("{k}: {v}\r\n"))
        .collect();
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if stream.write_all(request.as_bytes()).is_err() {
        return Reply::NoAnswer;
    }
    // "HTTP/1.1 204" is all we need.
    let mut head = [0u8; 12];
    match stream.read_exact(&mut head) {
        Ok(()) => std::str::from_utf8(&head[9..])
            .ok()
            .and_then(|code| code.parse().ok())
            .map_or(Reply::NoAnswer, Reply::Status),
        Err(_) => Reply::NoAnswer,
    }
}
