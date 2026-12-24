//! Antigravity. Its hooks tell what a conversation does, but none tells that it
//! waits for an approval; the status line of its command line does. Both leave
//! out all conversation text and tool arguments.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{Report, field, folder, mcp_or_tool, title};
use crate::domain::{Event, Reason, State, Subagent, SubagentStatus, Task};
use crate::foundation::files;

const SOURCE: &str = "antigravity";

pub(super) fn report(payload: &Value, at: u64) -> Report {
    Report {
        event: event(payload, at),
        may_start: true,
        // Antigravity passes no plugin options; the last known choice stays.
        settings_are_current: false,
    }
}

fn event(payload: &Value, at: u64) -> Option<Event> {
    let name = field(payload, "hookEventName")?;
    let conversation = field(payload, "conversationId")?;
    // Older versions do not send the root; there a subagent gets a card of its own.
    let root = field(payload, "rootConversationId").unwrap_or(conversation);
    let inside = (conversation != root).then(|| conversation.to_owned());
    let mut event = Event {
        source: SOURCE.into(),
        session: root.into(),
        project: Some(folder(
            payload["workspacePaths"][0]
                .as_str()
                .or_else(|| field(payload, "cwd"))
                .unwrap_or_default(),
        )),
        at: Some(at),
        ..Event::default()
    };
    let idle = payload["fullyIdle"].as_bool().unwrap_or(true);
    if let Some(id) = &inside {
        let status = match name {
            "SessionStart" => Some(SubagentStatus::Running),
            "Stop" if idle => Some(SubagentStatus::Stopped),
            _ => None,
        };
        if let Some(status) = status {
            event.subagent = Some(Subagent {
                id: id.clone(),
                kind: "agent".into(),
                status,
            });
            return Some(event);
        }
    }
    event.agent = inside;
    let tool = field(&payload["toolCall"], "name");
    let (state, reason) = match name {
        "PreInvocation" | "PostToolUse" => (State::Working, Some(Reason::Thinking)),
        "PreToolUse" if tool == Some("ask_question") => (State::Waiting, Some(Reason::Question)),
        "PreToolUse" => (State::Working, Some(Reason::Tool)),
        "Stop" if field(payload, "error").is_some() => (State::Waiting, Some(Reason::Error)),
        "Stop" => (State::Done, None),
        _ => return None,
    };
    event.state = Some(state);
    event.reason = reason;
    if reason == Some(Reason::Tool) {
        event.detail = tool.map(mcp_or_tool);
    }
    if matches!(name, "PreInvocation" | "Stop") {
        event.title = field(payload, "transcriptPath")
            .and_then(|path| title::from_antigravity(Path::new(path), root));
    }
    Some(event)
}

/// What the status line knows. It runs many times a second, so `last` holds what
/// the previous run saw, and only a change makes an event.
pub(super) fn status(payload: &Value, last: Option<&str>, at: u64) -> (String, Option<Event>) {
    let state = field(payload, "agent_state").unwrap_or_default();
    let title = field(payload, "conversation_title");
    let running = payload["task_count"].as_u64().unwrap_or(0).min(99);
    let seen = format!("{state}\n{}\n{running}", title.unwrap_or_default());
    let before = last.map(|last| last.split('\n').next().unwrap_or_default());
    let change = match (before, state) {
        _ if last == Some(seen.as_str()) => None,
        // `tool_use` lasts exactly as long as the person is asked something.
        (_, "tool_use") => Some(State::Waiting),
        (_, "working" | "thinking") => Some(State::Working),
        // A cancelled turn ends without a Stop hook. Idle before any work is no news.
        (Some("tool_use" | "working" | "thinking" | "idle"), "idle") => Some(State::Done),
        _ => None,
    };
    let event = change.and_then(|state| {
        Some(Event {
            source: SOURCE.into(),
            session: field(payload, "conversation_id")?.into(),
            project: field(payload, "cwd").map(folder),
            title: title.map(Into::into),
            state: Some(state),
            // It tells how many there are, not which.
            tasks: Some(
                (0..running)
                    .map(|n| Task {
                        id: n.to_string(),
                        kind: "task".into(),
                    })
                    .collect(),
            ),
            at: Some(at),
            ..Event::default()
        })
    });
    (seen, event)
}

/// What the status line shows in place of the built-in one.
pub(super) fn line(payload: &Value) -> String {
    let model = payload["model"]["display_name"].as_str();
    let used = payload["context_window"]["used_percentage"].as_f64();
    let parts = [
        model.map(str::to_owned),
        used.map(|used| format!("{used:.0}% context")),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// Where the previous run's view of a conversation is kept.
pub(super) struct Seen(PathBuf);

impl Seen {
    pub fn new(data_dir: &Path, conversation: &str) -> Option<Seen> {
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '-';
        let valid = !conversation.is_empty() && conversation.len() <= 64;
        (valid && conversation.chars().all(plain))
            .then(|| Seen(data_dir.join("antigravity").join(conversation)))
    }

    pub fn read(&self) -> Option<String> {
        std::fs::read_to_string(&self.0).ok()
    }

    pub fn write(&self, seen: &str) {
        if self.read().is_none() {
            self.forget_old_ones();
        }
        let _ = files::write(&self.0, seen.as_bytes());
    }

    fn forget_old_ones(&self) {
        let week = std::time::Duration::from_secs(7 * 24 * 3600);
        let old = |path: &Path| {
            let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok()?;
            Some(modified.elapsed().ok()? > week)
        };
        for entry in self
            .0
            .parent()
            .and_then(|d| std::fs::read_dir(d).ok())
            .into_iter()
            .flatten()
            .flatten()
        {
            if old(&entry.path()) == Some(true) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn hook(name: &str, extra: Value) -> Value {
        let mut p = json!({
            "hookEventName": name, "conversationId": "root", "rootConversationId": "root",
            "workspacePaths": ["/x/shop"], "cwd": "/x/other", "lastUserInput": "SECRET",
        });
        for (k, v) in extra.as_object().unwrap() {
            p[k] = v.clone();
        }
        p
    }

    fn child(name: &str, extra: Value) -> Value {
        let mut p = hook(name, extra);
        p["conversationId"] = json!("child");
        p
    }

    fn tool(name: &str) -> Value {
        json!({ "toolCall": { "name": name, "args": { "CommandLine": "SECRET" } }, "result": "SECRET" })
    }

    #[test]
    fn every_hook_has_its_state() {
        for (payload, expected) in [
            (
                hook("PreInvocation", json!({})),
                (State::Working, Some(Reason::Thinking), None),
            ),
            (
                hook("PreToolUse", tool("run_command")),
                (State::Working, Some(Reason::Tool), Some("run_command")),
            ),
            (
                hook("PreToolUse", tool("ask_question")),
                (State::Waiting, Some(Reason::Question), None),
            ),
            (
                hook("PostToolUse", tool("run_command")),
                (State::Working, Some(Reason::Thinking), None),
            ),
            (
                hook("Stop", json!({ "error": "" })),
                (State::Done, None, None),
            ),
            (
                hook("Stop", json!({ "error": "SECRET" })),
                (State::Waiting, Some(Reason::Error), None),
            ),
        ] {
            let e = event(&payload, 3).unwrap();
            assert_eq!((e.state.unwrap(), e.reason, e.detail.as_deref()), expected);
            assert_eq!(
                (e.session.as_str(), e.project.as_deref()),
                ("root", Some("shop"))
            );
            assert!(!serde_json::to_string(&e).unwrap().contains("SECRET"));
        }
        for quiet in ["SessionStart", "PostInvocation", "Unknown"] {
            assert!(event(&hook(quiet, json!({})), 3).is_none(), "{quiet}");
        }
    }

    #[test]
    fn a_child_conversation_is_a_subagent_of_the_root() {
        let start = event(&child("SessionStart", json!({})), 1).unwrap();
        assert_eq!(start.session, "root");
        assert_eq!(start.subagent.unwrap().status, SubagentStatus::Running);
        let work = event(&child("PreToolUse", tool("run_command")), 2).unwrap();
        assert_eq!(work.agent.as_deref(), Some("child"));
        let pause = event(&child("Stop", json!({ "fullyIdle": false })), 3).unwrap();
        assert!(pause.subagent.is_none());
        let stop = event(&child("Stop", json!({ "fullyIdle": true })), 4).unwrap();
        assert_eq!(stop.subagent.unwrap().status, SubagentStatus::Stopped);
    }

    fn state_after(last: Option<&str>, now: &str) -> Option<State> {
        let payload = json!({ "agent_state": now, "conversation_id": "c", "cwd": "/x/shop" });
        let last = last.map(|state| format!("{state}\n\n0"));
        status(&payload, last.as_deref(), 1).1.and_then(|e| e.state)
    }

    #[test]
    fn the_status_line_reports_only_changes() {
        assert_eq!(state_after(None, "authenticating"), None);
        assert_eq!(state_after(None, "idle"), None);
        assert_eq!(state_after(Some("authenticating"), "idle"), None);
        assert_eq!(state_after(Some("idle"), "working"), Some(State::Working));
        assert_eq!(state_after(Some("working"), "working"), None);
        assert_eq!(
            state_after(Some("working"), "tool_use"),
            Some(State::Waiting)
        );
        assert_eq!(
            state_after(Some("tool_use"), "working"),
            Some(State::Working)
        );
        assert_eq!(state_after(Some("tool_use"), "idle"), Some(State::Done));
    }

    #[test]
    fn a_new_name_is_reported_without_a_new_state() {
        let payload = json!({ "agent_state": "working", "conversation_id": "c", "conversation_title": "Chat" });
        let (seen, e) = status(&payload, Some("working\n\n0"), 1);
        assert_eq!(e.unwrap().title.as_deref(), Some("Chat"));
        assert!(status(&payload, Some(&seen), 2).1.is_none());
    }

    #[test]
    fn the_status_line_shows_model_and_context() {
        let full = json!({ "model": { "display_name": "Neon" }, "context_window": { "used_percentage": 4.03 } });
        assert_eq!(line(&full), "Neon · 4% context");
        assert_eq!(line(&json!({})), "");
    }

    #[test]
    fn what_was_seen_is_kept_per_conversation() {
        let dir = std::env::temp_dir().join(format!("agent-lamp-seen-{}", std::process::id()));
        let seen = Seen::new(&dir, "0-a").unwrap();
        assert_eq!(seen.read(), None);
        seen.write("working\nChat");
        assert_eq!(seen.read().as_deref(), Some("working\nChat"));
        for unsafe_id in ["", "../x", "a/b", &"a".repeat(65)] {
            assert!(Seen::new(&dir, unsafe_id).is_none());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_number_of_background_tasks_is_news() {
        let with = |count: u64| json!({ "agent_state": "idle", "conversation_id": "c", "task_count": count });
        let e = status(&with(2), Some("idle\n\n0"), 1).1.unwrap();
        assert_eq!(e.tasks.unwrap().len(), 2);
        let e = status(&with(0), Some("idle\n\n2"), 2).1.unwrap();
        assert_eq!(e.tasks, Some(Vec::new()));
    }
}
