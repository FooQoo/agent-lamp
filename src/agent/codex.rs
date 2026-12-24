//! Codex.

use serde_json::Value;

use super::contract::{Agent, Reading};
use super::shared::{self, field};
use super::title;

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
        shared::reading(payload, shared::signal(payload, &["request_user_input"])?)
    }

    fn title(&self, payload: &Value) -> Option<String> {
        title::from_codex_index(field(payload, "session_id")?)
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
}
