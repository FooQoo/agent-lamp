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
        // Windows tries a closed port again for two seconds before it says so.
        Err(e) if cfg!(windows) && e.kind() == ErrorKind::TimedOut => return Reply::NotRunning,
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    /// Answers one request with `reply` and returns what was asked.
    fn answer(reply: &'static str) -> (u16, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let asked = std::thread::spawn(move || {
            let mut stream = listener.accept().unwrap().0;
            let mut buffer = [0; 1024];
            let n = stream.read(&mut buffer).unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
            String::from_utf8_lossy(&buffer[..n]).into_owned()
        });
        (port, asked)
    }

    #[test]
    fn a_post_carries_its_headers_and_body() {
        let (port, asked) = answer("HTTP/1.1 204 No Content\r\n\r\n");
        assert_eq!(
            post(port, "/v1/events", &[("X-Test", "1")], "[1]"),
            Reply::Status(204)
        );
        let asked = asked.join().unwrap();
        assert!(asked.starts_with("POST /v1/events HTTP/1.1\r\n"), "{asked}");
        for part in ["X-Test: 1\r\n", "Content-Length: 3\r\n", "\r\n\r\n[1]"] {
            assert!(asked.contains(part), "{asked}");
        }
        assert!(asked.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
    }

    #[test]
    fn something_that_does_not_speak_http_gives_no_answer() {
        let (port, _asked) = answer("hello there, stranger");
        assert_eq!(post(port, "/", &[], ""), Reply::NoAnswer);
    }

    #[test]
    fn a_closed_port_is_not_running() {
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        assert_eq!(post(port, "/", &[], ""), Reply::NotRunning);
        assert!(!accepts(port));
    }
}
