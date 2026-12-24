//! Sample cards, sent the way a real agent sends them.

use std::process::ExitCode;

use serde_json::json;

use crate::foundation::clock::now_ms;
use crate::foundation::local_http::{self, Reply};
use crate::foundation::settings::Settings;

pub(super) fn run(settings: &Settings, clear: bool) -> ExitCode {
    if !clear && !super::start(settings) {
        return super::fail("the board did not start");
    }
    let now = now_ms();
    let card = |id: &str,
                project: &str,
                title: &str,
                state: &str,
                reason: &str,
                detail: &str,
                minutes: u64| {
        json!({ "source": if id == "3" { "codex" } else { "claude-code" }, "session": format!("demo-{id}"), "project": project, "title": title,
                "state": if clear { "ended" } else { state }, "reason": Some(reason).filter(|r| !r.is_empty()), "detail": detail,
                "at": if clear { now } else { now - minutes * 60_000 } })
    };
    let mut events = vec![
        card(
            "1",
            "shop",
            "Fix the checkout page",
            "waiting",
            "permission",
            "Bash",
            1,
        ),
        card("2", "blog", "Draft the article", "done", "", "", 3),
        card(
            "3",
            "api",
            "Make search faster",
            "waiting",
            "question",
            "",
            9,
        ),
        card("4", "app", "Add tests", "working", "tool", "Edit", 4),
    ];
    if !clear {
        for (id, kind) in [("a", "Explore"), ("b", "Explore"), ("c", "Plan")] {
            events.push(
                json!({ "source": "claude-code", "session": "demo-4", "project": "app",
                "subagent": { "id": id, "type": kind, "status": "running" } }),
            );
        }
    }
    if !clear {
        events[1]["tasks"] = json!([{ "id": "t", "type": "shell" }]);
    }
    let body = serde_json::Value::from(events).to_string();
    match local_http::post(settings.port, "/v1/events", &[], &body) {
        Reply::Status(204) => ExitCode::SUCCESS,
        _ => super::fail("the board did not take the sample cards"),
    }
}
