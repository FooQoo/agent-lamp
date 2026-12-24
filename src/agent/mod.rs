//! The hook: reads what an agent reports on stdin and sends it to the board.
//! It never prints, never fails, and never holds the agent up for long.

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
    let tool = match agent {
        "claude" => payload::Tool::Claude,
        "codex" => payload::Tool::Codex,
        _ => return,
    };
    let report = payload::report(tool, &payload, at);
    send(&Settings::load(), &report);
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
