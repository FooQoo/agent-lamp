//! Runs the real binary: hooks, the server they start, and the network board.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// A board of its own: a temporary home and two free ports.
struct Lamp {
    home: PathBuf,
    port: u16,
    _alone: MutexGuard<'static, ()>,
}

/// One test at a time. On macOS a socket opened while another thread starts a
/// child can leak into that child, which then holds the port.
static ALONE: Mutex<()> = Mutex::new(());

impl Lamp {
    fn new() -> Lamp {
        let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let home = std::env::temp_dir().join(format!("agent-lamp-{}-{id}", std::process::id()));
        // Below the range the system hands out by itself.
        let first = 20_000 + (std::process::id() % 200) as u16 * 100 + id as u16 * 2;
        let free = |p: u16| TcpListener::bind(("127.0.0.1", p)).is_ok();
        let port = (0..5)
            .map(|round| first + round * 20)
            .find(|p| free(*p) && free(p + 1))
            .expect("two free ports");
        Lamp { home, port, _alone }
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_agent-lamp"));
        c.args(args)
            .env("AGENT_LAMP_HOME", &self.home)
            .env("AGENT_LAMP_PORT", self.port.to_string())
            .env("AGENT_LAMP_NO_BROWSER", "1")
            .env_remove("AGENT_LAMP_LAN")
            .env_remove("CLAUDE_PLUGIN_OPTION_LAN_BOARD")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }

    fn start_hook(&self, payload: &Value, env: &[(&str, &str)]) -> Child {
        let mut child = self
            .command(&["hook", "--agent", "claude"])
            .envs(env.iter().copied())
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(payload.to_string().as_bytes()).unwrap();
        child
    }

    fn hook(&self, payload: &Value, env: &[(&str, &str)]) {
        silent(self.start_hook(payload, env).wait_with_output().unwrap());
    }

    fn request(&self, port: u16, head: &str, body: &str) -> (u16, String) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
        let length = body.len();
        write!(
            s,
            "{head}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        let (mut all, mut part) = (Vec::new(), [0; 4096]);
        while let Ok(n @ 1..) = s.read(&mut part) {
            all.extend_from_slice(&part[..n]);
        }
        let text = String::from_utf8_lossy(&all).into_owned();
        (text[9..12].parse().unwrap(), text)
    }

    fn get(&self, port: u16, path: &str) -> (u16, String) {
        self.request(
            port,
            &format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}"),
            "",
        )
    }

    fn cards(&self) -> Vec<Value> {
        let (_, text) = self.get(self.port, "/v1/sessions");
        let body = text.split_once("\r\n\r\n").unwrap().1;
        let v: Value = serde_json::from_str(body).unwrap();
        v["sessions"].as_array().unwrap().clone()
    }

    fn running(&self) -> bool {
        TcpStream::connect(("127.0.0.1", self.port)).is_ok()
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.home.join("server.log")).unwrap_or_default()
    }

    fn starts(&self) -> usize {
        self.log().matches(" on 127.0.0.1:").count()
    }
}

impl Drop for Lamp {
    fn drop(&mut self) {
        let _ = self.command(&["stop"]).output();
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

fn silent(out: Output) {
    assert!(out.status.success());
    assert!(out.stdout.is_empty() && out.stderr.is_empty(), "{out:?}");
}

fn payload(event: &str, session: &str) -> Value {
    json!({ "hook_event_name": event, "session_id": session, "cwd": "/x/app", "tool_name": "Bash" })
}

fn until(what: &str, done: impl Fn() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < Duration::from_secs(5), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn ten_hooks_at_once_start_one_server_and_all_arrive() {
    let lamp = Lamp::new();
    let hooks: Vec<Child> = (0..10)
        .map(|i| lamp.start_hook(&payload("UserPromptSubmit", &i.to_string()), &[]))
        .collect();
    hooks
        .into_iter()
        .for_each(|h| silent(h.wait_with_output().unwrap()));
    assert_eq!(lamp.cards().len(), 10);
    assert_eq!(lamp.starts(), 1, "{}", lamp.log());
}

#[test]
fn a_session_goes_from_working_to_waiting_to_done_and_leaves() {
    let lamp = Lamp::new();
    for (event, state) in [
        ("UserPromptSubmit", "working"),
        ("PermissionRequest", "waiting"),
        ("PostToolUse", "working"),
        ("Stop", "done"),
    ] {
        lamp.hook(&payload(event, "s"), &[]);
        assert_eq!(lamp.cards()[0]["state"], state, "{event}");
    }
    lamp.hook(&payload("SessionEnd", "s"), &[]);
    assert!(lamp.cards().is_empty());
}

#[test]
fn stop_keeps_hooks_from_starting_it_until_open() {
    let lamp = Lamp::new();
    lamp.hook(&payload("Stop", "s"), &[]);
    assert!(lamp.command(&["stop"]).output().unwrap().status.success());
    until("it stops", || !lamp.running());
    lamp.hook(&payload("Stop", "s"), &[]);
    assert!(!lamp.running());
    assert!(lamp.command(&["open"]).output().unwrap().status.success());
    assert!(lamp.running());
}

#[test]
fn the_network_board_only_shows_and_only_with_the_token() {
    let lamp = Lamp::new();
    let on = [("CLAUDE_PLUGIN_OPTION_LAN_BOARD", "true")];
    lamp.hook(&payload("SessionStart", "s"), &on);
    lamp.hook(&payload("Stop", "s"), &on);
    let token = std::fs::read_to_string(lamp.home.join("token")).unwrap();
    let (token, lan) = (token.trim(), lamp.port + 1);
    let status = |path: &str| lamp.get(lan, path).0;
    assert_eq!(status("/"), 403);
    assert_eq!(status("/?k=wrong"), 403);
    assert_eq!(status("/v1/stream"), 403);
    assert_eq!(status(&format!("/?k={token}")), 200);
    assert_eq!(status("/board.js"), 200);
    assert_eq!(status("/icon-180.png"), 200);
    for private in ["/pair", "/v1/sessions", "/sw.js", "/manifest.webmanifest"] {
        assert_eq!(status(&format!("{private}?k={token}")), 404);
    }
    let (code, feed) = lamp.get(lan, &format!("/v1/stream?k={token}"));
    assert_eq!(code, 200);
    assert!(feed.contains(r#""state":"done""#), "{feed}");
    let head =
        format!("POST /v1/events?k={token} HTTP/1.1\r\nHost: x\r\nContent-Type: application/json");
    assert_eq!(lamp.request(lan, &head, "[]").0, 404);
    let (_, pair) = lamp.get(lamp.port, "/pair");
    assert!(pair.contains("<svg") && pair.contains(token));
}

#[test]
fn the_local_side_refuses_other_names_and_plain_posts() {
    let lamp = Lamp::new();
    lamp.hook(&payload("Stop", "s"), &[]);
    let send = |head: &str| lamp.request(lamp.port, head, "[]").0;
    assert_eq!(send("GET /pair HTTP/1.1\r\nHost: evil.example"), 421);
    let host = format!("Host: 127.0.0.1:{}", lamp.port);
    assert_eq!(
        send(&format!(
            "POST /v1/events HTTP/1.1\r\n{host}\r\nContent-Type: text/plain"
        )),
        415
    );
    assert_eq!(
        send(&format!(
            "POST /v1/shutdown HTTP/1.1\r\n{host}\r\nContent-Type: text/plain"
        )),
        415
    );
}

#[test]
fn a_changed_setting_restarts_it_and_keeps_the_cards() {
    let lamp = Lamp::new();
    lamp.hook(&payload("Stop", "s"), &[]);
    let on = [("CLAUDE_PLUGIN_OPTION_LAN_BOARD", "true")];
    lamp.hook(&payload("SessionStart", "new"), &on);
    assert_eq!(lamp.starts(), 2, "{}", lamp.log());
    assert_eq!(lamp.cards()[0]["state"], "done");
    assert!(TcpStream::connect(("127.0.0.1", lamp.port + 1)).is_ok());
    // A session that began earlier still has the old option: it changes nothing.
    let off = [("CLAUDE_PLUGIN_OPTION_LAN_BOARD", "false")];
    lamp.hook(&payload("Stop", "s"), &off);
    assert_eq!(lamp.starts(), 2);
}

#[test]
fn a_server_that_does_not_answer_holds_no_one_up() {
    let lamp = Lamp::new();
    let _silent = TcpListener::bind(("127.0.0.1", lamp.port)).unwrap();
    let start = Instant::now();
    lamp.hook(&payload("Interrupt", "s"), &[]);
    lamp.hook(&payload("PreToolUse", "s"), &[]);
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "{:?}",
        start.elapsed()
    );
}

#[test]
fn an_unused_server_stops_by_itself() {
    let lamp = Lamp::new();
    let idle = [("AGENT_LAMP_IDLE_SECS", "1")];
    lamp.hook(&payload("Stop", "s"), &idle);
    std::thread::sleep(Duration::from_millis(1500));
    assert!(lamp.running(), "a card keeps it running");
    lamp.hook(&payload("SessionEnd", "s"), &idle);
    until("it stops", || !lamp.running());
}

#[test]
fn an_antigravity_approval_shows_from_hook_and_status_line_together() {
    let lamp = Lamp::new();
    let run = |args: &[&str], payload: Value| {
        let mut child = lamp.command(args).stdin(Stdio::piped()).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(payload.to_string().as_bytes()).unwrap();
        drop(stdin);
        child.wait_with_output().unwrap()
    };
    let hook = |name: &str| {
        let payload = json!({ "hookEventName": name, "conversationId": "c", "workspacePaths": ["/x/shop"],
                              "toolCall": { "name": "run_command" } });
        silent(run(&["hook", "--agent", "agy"], payload));
    };
    let line = |state: &str| {
        let payload = json!({ "agent_state": state, "conversation_id": "c", "conversation_title": "Pay",
                              "model": { "display_name": "Neon" } });
        run(&["status-line", "--agent", "agy"], payload)
    };
    let shown = || {
        let card = &lamp.cards()[0];
        [&card["state"], &card["reason"], &card["detail"]]
            .map(|v| v.as_str().unwrap_or("-").to_owned())
    };
    hook("PreInvocation");
    line("working");
    hook("PreToolUse");
    assert_eq!(shown(), ["working", "tool", "run_command"]);
    assert_eq!(line("tool_use").stdout, b"Neon\n");
    assert_eq!(shown(), ["waiting", "permission", "run_command"]);
    line("working");
    assert_eq!(shown(), ["working", "tool", "run_command"]);
    line("idle");
    assert_eq!(shown()[0], "done");
    assert_eq!(lamp.cards()[0]["title"], "Pay");
}

#[test]
fn broken_input_never_reaches_the_agent() {
    let lamp = Lamp::new();
    for agent in ["claude", "codex", "agy", "unknown"] {
        for input in ["", "not json", "[]", "{\"hook_event_name\":5}"] {
            let mut child = lamp
                .command(&["hook", "--agent", agent])
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            child
                .stdin
                .take()
                .unwrap()
                .write_all(input.as_bytes())
                .unwrap();
            silent(child.wait_with_output().unwrap());
        }
    }
    assert!(!lamp.running());
}
