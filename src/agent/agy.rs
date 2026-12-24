//! Antigravity. Its hooks tell when a conversation works, asks a question, or is
//! done. None tells that it waits for an approval. No conversation text or tool
//! arguments leave this module.

use std::path::Path;

use serde_json::Value;

use super::{Report, field, folder, mcp_or_tool, title};
use crate::domain::{Event, Reason, State};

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
    // A subagent is a conversation of its own below the root: not a chat of the user's.
    if field(payload, "rootConversationId").is_some_and(|root| root != conversation) {
        return None;
    }
    let mut event = Event {
        source: SOURCE.into(),
        session: conversation.into(),
        project: Some(folder(
            payload["workspacePaths"][0]
                .as_str()
                .or_else(|| field(payload, "cwd"))
                .unwrap_or_default(),
        )),
        at: Some(at),
        ..Event::default()
    };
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
            .and_then(|path| title::from_antigravity(Path::new(path), conversation));
    }
    Some(event)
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
    fn subagents_of_a_conversation_are_left_out() {
        for name in ["SessionStart", "PreInvocation", "PreToolUse", "Stop"] {
            let mut inside = hook(name, tool("run_command"));
            inside["conversationId"] = json!("child");
            assert!(event(&inside, 1).is_none(), "{name}");
        }
    }

    #[test]
    fn versions_that_do_not_name_the_root_still_get_a_card() {
        let mut old = hook("PreInvocation", json!({}));
        old.as_object_mut().unwrap().remove("rootConversationId");
        assert_eq!(event(&old, 1).unwrap().session, "root");
    }
}
