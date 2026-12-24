//! The hook: reads what an agent reports on stdin and sends it to the board.
//! It never prints, never fails, and never holds the agent up for long.

mod agy;
mod payload;
mod title;

use std::io::Read;

use serde_json::Value;

use crate::autostart;
use crate::domain::Event;
use crate::foundation::clock::now_ms;
use crate::foundation::local_http::{self, Reply};
use crate::foundation::settings::{Settings, VERSION};

/// What one hook call asks the board to do.
#[derive(Debug, Default)]
struct Report {
    event: Option<Event>,
    /// Whether this call may start the server. Not for events that the agent waits for.
    may_start: bool,
    /// A new session has the current plugin options; an older one may not.
    settings_are_current: bool,
}

pub fn run(agent: &str) {
    // Taken first: reading the title takes time, and `at` orders the events.
    let at = now_ms();
    let mut input = String::new();
    if std::io::stdin().read_to_string(&mut input).is_err() {
        return;
    }
    let Ok(payload) = serde_json::from_str::<Value>(&input) else {
        return;
    };
    let report = match agent {
        "claude" => payload::report(payload::Tool::Claude, &payload, at),
        "codex" => payload::report(payload::Tool::Codex, &payload, at),
        "agy" => agy::report(&payload, at),
        _ => return,
    };
    send(&Settings::load(), &report);
}

/// The status line of Antigravity: reports a change and returns the text to show.
pub fn status_line() -> String {
    let at = now_ms();
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let Ok(payload) = serde_json::from_str::<Value>(&input) else {
        return String::new();
    };
    let settings = Settings::load();
    let conversation = field(&payload, "conversation_id").unwrap_or_default();
    if let Some(memory) = agy::Seen::new(&settings.data_dir, conversation) {
        let last = memory.read();
        let (seen, event) = agy::status(&payload, last.as_deref(), at);
        if last.as_deref() != Some(seen.as_str()) {
            memory.write(&seen);
        }
        if event.is_some() {
            let report = Report {
                event,
                may_start: true,
                settings_are_current: false,
            };
            send(&settings, &report);
        }
    }
    agy::line(&payload)
}

fn field<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key)?.as_str().filter(|v| !v.is_empty())
}

/// A tool's name; for an MCP tool, its server.
fn mcp_or_tool(name: &str) -> String {
    match name.strip_prefix("mcp__") {
        Some(rest) => format!("MCP {}", rest.split("__").next().unwrap_or_default()),
        None => name.to_owned(),
    }
}

/// The folder's name. A Claude Code worktree counts as its repository.
fn folder(path: &str) -> String {
    let path = path.replace('\\', "/");
    let repository = path.split("/.claude/worktrees/").next().unwrap_or_default();
    let name = repository.rsplit('/').find(|part| !part.is_empty());
    name.unwrap_or("unknown").to_owned()
}

fn send(settings: &Settings, report: &Report) {
    if report.settings_are_current {
        settings.remember_lan();
    }
    let body = match &report.event {
        Some(event) => serde_json::to_string(event).unwrap_or_default(),
        None if report.settings_are_current => "[]".to_owned(),
        None => return,
    };
    let lan = if settings.lan { "1" } else { "0" };
    let mut headers = Vec::new();
    if report.may_start {
        headers.push(("X-Agent-Lamp-Version", VERSION));
    }
    if report.settings_are_current {
        headers.push(("X-Agent-Lamp-Lan", lan));
    }
    let post = || local_http::post(settings.port, "/v1/events", &headers, &body);
    // 409: the server makes room for this version or these settings.
    let replaced = match post() {
        Reply::NotRunning => false,
        Reply::Status(409) => true,
        _ => return,
    };
    if report.may_start && autostart::from_hook(settings, replaced) {
        post();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_named_by_their_last_part() {
        for (path, name) in [
            ("/x/dev/app", "app"),
            ("/x/dev/app/", "app"),
            ("/x/app/.claude/worktrees/feature/src", "app"),
            ("C:\\dev\\app", "app"),
            ("/x/日本語", "日本語"),
            ("/", "unknown"),
            ("", "unknown"),
        ] {
            assert_eq!(folder(path), name, "{path}");
        }
    }

    #[test]
    fn mcp_tools_are_named_by_their_server() {
        assert_eq!(mcp_or_tool("mcp__pencil__execute"), "MCP pencil");
        assert_eq!(mcp_or_tool("Bash"), "Bash");
    }

    #[test]
    fn empty_fields_count_as_missing() {
        let payload = serde_json::json!({ "a": "", "b": 1, "c": "x" });
        assert_eq!(field(&payload, "a").or(field(&payload, "b")), None);
        assert_eq!(field(&payload, "c"), Some("x"));
    }
}
