//! Codex.

use serde_json::Value;

use super::contract::{Agent, Reading, Signal};
use super::records;
use super::shared::{self, field};

pub(super) struct Codex;

impl Agent for Codex {
    fn name(&self) -> &'static str {
        "codex"
    }

    fn source(&self) -> &'static str {
        "codex"
    }

    fn read(&self, payload: &Value) -> Option<Reading> {
        // It replays a recorded call for review: nothing runs, and no end follows.
        if payload.get("review_only").and_then(Value::as_bool) == Some(true) {
            return None;
        }
        let signal = match shared::signal(payload, &["request_user_input"])? {
            // Codex runs this hook also when a reviewer of its own is about to answer.
            // Only rules of an administrator still ask the person then; hooks cannot tell.
            Signal::NeedsPermission(Some(tool))
                if field(payload, "transcript_path").is_some_and(records::codex_reviews_itself) =>
            {
                Signal::UsesTool(tool)
            }
            signal => signal,
        };
        shared::reading(payload, signal)
    }

    fn title(&self, payload: &Value) -> Option<String> {
        records::codex_title(field(payload, "session_id")?)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_replayed_call_is_no_news() {
        let mut payload =
            json!({ "hook_event_name": "PreToolUse", "session_id": "s", "tool_name": "Bash" });
        assert!(Codex.read(&payload).is_some());
        payload["review_only"] = json!(true);
        assert!(Codex.read(&payload).is_none());
    }

    #[test]
    fn a_question_that_codex_answers_itself_does_not_wait_for_the_person() {
        let path = std::env::temp_dir().join(format!("agent-lamp-turn-{}", std::process::id()));
        let asked = |reviewer: &str| {
            let turn =
                json!({ "type": "turn_context", "payload": { "approvals_reviewer": reviewer } });
            std::fs::write(&path, format!("{turn}\n")).unwrap();
            let payload = json!({ "hook_event_name": "PermissionRequest", "session_id": "s",
                "tool_name": "Bash", "transcript_path": path });
            Codex.read(&payload).unwrap().signal
        };
        assert_eq!(asked("auto_review"), Signal::UsesTool("Bash".into()));
        let waits = Signal::NeedsPermission(Some("Bash".into()));
        assert_eq!(asked("user"), waits);
        assert_eq!(asked("something new"), waits);
        let _ = std::fs::remove_file(&path);
    }
}
