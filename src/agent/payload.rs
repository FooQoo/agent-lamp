//! The hook payloads of Claude Code. Codex sends the same events with the same
//! fields; [`Tool`] holds what differs. Only metadata leaves this module: no prompt,
//! message, command, or other tool input.

use serde_json::Value;

use super::{Report, field, folder, mcp_or_tool, title};

/// A tool whose hooks send these payloads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Tool {
    Claude,
    Codex,
}

impl Tool {
    fn source(self) -> &'static str {
        match self {
            Tool::Claude => "claude-code",
            Tool::Codex => "codex",
        }
    }

    /// The chat's name, when the payload does not carry it.
    fn title(self, payload: &Value) -> Option<String> {
        match self {
            Tool::Claude => title::from_transcript(field(payload, "transcript_path")?),
            Tool::Codex => title::from_codex_index(field(payload, "session_id")?),
        }
    }
}
use crate::domain::{Event, Reason, State, Subagent, SubagentStatus, Task};

pub(super) fn report(tool: Tool, payload: &Value, at: u64) -> Report {
    let name = field(payload, "hook_event_name").unwrap_or_default();
    Report {
        event: event(tool, payload, at),
        // The tools wait for Interrupt hooks and give SessionEnd little time.
        may_start: !matches!(name, "Interrupt" | "SessionEnd"),
        settings_are_current: name == "SessionStart",
    }
}

fn event(tool: Tool, payload: &Value, at: u64) -> Option<Event> {
    // Codex replays a recorded call for review: nothing runs and no end follows.
    if payload.get("review_only").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let name = field(payload, "hook_event_name")?;
    let mut event = Event {
        source: tool.source().into(),
        session: field(payload, "session_id")?.into(),
        project: Some(folder(field(payload, "cwd").unwrap_or_default())),
        agent: field(payload, "agent_id").map(Into::into),
        at: Some(at),
        ..Event::default()
    };
    if let "SubagentStart" | "SubagentStop" = name {
        // Its own helpers (prompt suggestions, /btw) have no type.
        event.subagent = Some(Subagent {
            id: field(payload, "agent_id")?.into(),
            kind: field(payload, "agent_type")?.into(),
            status: if name == "SubagentStart" {
                SubagentStatus::Running
            } else {
                SubagentStatus::Stopped
            },
        });
        return Some(event);
    }
    let (state, reason) = state(name, payload)?;
    event.state = Some(state);
    event.reason = reason;
    event.detail = match reason {
        Some(Reason::Tool | Reason::Permission) => tool_name(payload),
        Some(Reason::Error) => field(payload, "error").map(Into::into),
        _ => None,
    };
    // The answer to a tool call that went to the background names the new task.
    event.task = field(&payload["tool_response"], "backgroundTaskId").map(|id| Task {
        id: id.into(),
        kind: "shell".into(),
    });
    event.tasks = tasks(payload);
    // Tool events are frequent, and the board remembers the name.
    if !matches!(name, "PreToolUse" | "PostToolUse" | "PostToolUseFailure") {
        event.title = field(payload, "session_title")
            .map(Into::into)
            .or_else(|| tool.title(payload));
    }
    Some(event)
}

fn state(name: &str, payload: &Value) -> Option<(State, Option<Reason>)> {
    let waiting = |reason| Some((State::Waiting, Some(reason)));
    let working = |reason| Some((State::Working, Some(reason)));
    let tool = field(payload, "tool_name");
    match name {
        "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure" | "PermissionDenied" => {
            working(Reason::Thinking)
        }
        "PreToolUse" | "PermissionRequest" => match tool {
            Some("AskUserQuestion" | "request_user_input") => waiting(Reason::Question),
            Some("ExitPlanMode") => waiting(Reason::PlanApproval),
            _ if name == "PreToolUse" => working(Reason::Tool),
            _ => waiting(Reason::Permission),
        },
        "Notification" => match field(payload, "notification_type")? {
            "permission_prompt" => Some((State::Waiting, None)),
            "elicitation_dialog" | "elicitation_url_dialog" => waiting(Reason::Input),
            "agent_needs_input" => waiting(Reason::Reply),
            _ => None,
        },
        "Elicitation" => waiting(Reason::Input),
        "Stop" => Some((State::Done, None)),
        "Interrupt" => Some((State::Done, Some(Reason::Interrupted))),
        "StopFailure" => waiting(Reason::Error),
        "SessionEnd" => Some((State::Ended, None)),
        _ => None,
    }
}

/// What still runs when a turn ends. Subagents have hooks of their own. Only the
/// kind is taken: the entries also hold commands and descriptions.
fn tasks(payload: &Value) -> Option<Vec<Task>> {
    let list = payload.get("background_tasks")?.as_array()?;
    let task = |entry: &Value| {
        let kind = field(entry, "type").filter(|kind| *kind != "subagent")?;
        Some(Task {
            id: field(entry, "id")?.into(),
            kind: kind.into(),
        })
    };
    Some(list.iter().filter_map(task).collect())
}

fn tool_name(payload: &Value) -> Option<String> {
    field(payload, "tool_name").map(mcp_or_tool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn payload(name: &str, extra: Value) -> Value {
        let mut p = json!({
            "session_id": "s", "hook_event_name": name,
            "cwd": "/Users/x/dev/app/.claude/worktrees/feature",
        });
        for (k, v) in extra.as_object().unwrap() {
            p[k] = v.clone();
        }
        p
    }

    #[test]
    fn names_what_the_chat_waits_for() {
        let request = |tool: &str| {
            let e = event(
                Tool::Claude,
                &payload("PermissionRequest", json!({ "tool_name": tool })),
                1,
            )
            .unwrap();
            assert_eq!(e.state, Some(State::Waiting));
            (e.reason.unwrap(), e.detail.unwrap_or_default())
        };
        assert_eq!(request("Bash"), (Reason::Permission, "Bash".into()));
        assert_eq!(request("AskUserQuestion").0, Reason::Question);
        assert_eq!(request("mcp__pencil__execute").1, "MCP pencil");
    }

    #[test]
    fn never_sends_conversation_or_tool_input() {
        let secret = json!({
            "tool_name": "Bash", "agent_id": "a", "agent_type": "Explore",
            "tool_input": { "command": "SECRET" }, "tool_response": "SECRET",
            "prompt": "SECRET", "message": "SECRET", "last_assistant_message": "SECRET",
            "error_details": "SECRET", "notification_type": "permission_prompt",
            "agent_transcript_path": "SECRET",
        });
        for name in [
            "UserPromptSubmit",
            "PreToolUse",
            "PostToolUse",
            "PostToolUseFailure",
            "PermissionRequest",
            "PermissionDenied",
            "Notification",
            "Elicitation",
            "Stop",
            "StopFailure",
            "Interrupt",
            "SessionEnd",
            "SubagentStart",
            "SubagentStop",
        ] {
            let e = event(Tool::Claude, &payload(name, secret.clone()), 1).expect(name);
            let sent = serde_json::to_string(&e).unwrap();
            assert!(!sent.contains("SECRET"), "{name}: {sent}");
            assert_eq!(e.project.as_deref(), Some("app"));
        }
    }

    #[test]
    fn codex_cards_are_told_apart() {
        let p = payload("PreToolUse", json!({ "tool_name": "request_user_input" }));
        let e = event(Tool::Codex, &p, 1).unwrap();
        assert_eq!(e.source, "codex");
        assert_eq!(e.reason, Some(Reason::Question));
        let replay = json!({ "tool_name": "Bash", "review_only": true });
        assert!(event(Tool::Codex, &payload("PreToolUse", replay), 1).is_none());
    }

    #[test]
    fn ignores_idle_notices_and_internal_agents() {
        let idle = json!({ "notification_type": "idle_prompt" });
        assert!(event(Tool::Claude, &payload("Notification", idle), 1).is_none());
        let internal = json!({ "agent_id": "a", "agent_type": "" });
        assert!(event(Tool::Claude, &payload("SubagentStart", internal), 1).is_none());
    }

    #[test]
    fn events_the_agent_waits_for_never_start_the_server() {
        let may = |name: &str| report(Tool::Claude, &payload(name, json!({})), 1).may_start;
        assert!(!may("Interrupt") && !may("SessionEnd"));
        assert!(may("SessionStart") && may("Stop"));
    }

    #[test]
    fn every_event_has_its_state() {
        use Reason::*;
        use State::*;
        for (name, extra, expected) in [
            (
                "UserPromptSubmit",
                json!({}),
                (Working, Some(Thinking), None),
            ),
            (
                "PreToolUse",
                json!({ "tool_name": "Edit" }),
                (Working, Some(Tool), Some("Edit")),
            ),
            (
                "PreToolUse",
                json!({ "tool_name": "ExitPlanMode" }),
                (Waiting, Some(PlanApproval), None),
            ),
            (
                "PostToolUse",
                json!({ "tool_name": "Edit" }),
                (Working, Some(Thinking), None),
            ),
            (
                "PostToolUseFailure",
                json!({ "tool_name": "Edit" }),
                (Working, Some(Thinking), None),
            ),
            (
                "PermissionDenied",
                json!({ "tool_name": "Edit" }),
                (Working, Some(Thinking), None),
            ),
            (
                "Notification",
                json!({ "notification_type": "permission_prompt" }),
                (Waiting, None, None),
            ),
            (
                "Notification",
                json!({ "notification_type": "elicitation_dialog" }),
                (Waiting, Some(Input), None),
            ),
            (
                "Notification",
                json!({ "notification_type": "agent_needs_input" }),
                (Waiting, Some(Reply), None),
            ),
            ("Elicitation", json!({}), (Waiting, Some(Input), None)),
            ("Stop", json!({}), (Done, None, None)),
            (
                "StopFailure",
                json!({ "error": "rate_limit" }),
                (Waiting, Some(Error), Some("rate_limit")),
            ),
            ("Interrupt", json!({}), (Done, Some(Interrupted), None)),
            ("SessionEnd", json!({}), (Ended, None, None)),
        ] {
            let e = event(super::Tool::Claude, &payload(name, extra), 7).expect(name);
            let got = (e.state.unwrap(), e.reason, e.detail.as_deref());
            assert_eq!(got, expected, "{name}");
            assert_eq!(e.at, Some(7));
        }
    }

    #[test]
    fn events_without_a_card_or_a_session_are_dropped() {
        assert!(event(Tool::Claude, &payload("SessionStart", json!({})), 1).is_none());
        assert!(event(Tool::Claude, &payload("PreCompact", json!({})), 1).is_none());
        assert!(event(Tool::Claude, &json!({ "hook_event_name": "Stop" }), 1).is_none());
        assert!(event(Tool::Claude, &json!([]), 1).is_none());
    }

    #[test]
    fn subagents_start_stop_and_mark_their_events() {
        let who = json!({ "agent_id": "a", "agent_type": "Plan", "tool_name": "Grep" });
        let start = event(Tool::Claude, &payload("SubagentStart", who.clone()), 1).unwrap();
        let running = start.subagent.unwrap();
        assert_eq!((running.id.as_str(), running.kind.as_str()), ("a", "Plan"));
        assert_eq!(running.status, SubagentStatus::Running);
        let stop = event(Tool::Claude, &payload("SubagentStop", who.clone()), 1).unwrap();
        assert_eq!(stop.subagent.unwrap().status, SubagentStatus::Stopped);
        let inside = event(Tool::Claude, &payload("PreToolUse", who), 1).unwrap();
        assert_eq!(inside.agent.as_deref(), Some("a"));
    }

    #[test]
    fn a_name_the_user_chose_comes_with_the_payload() {
        let named = payload("Stop", json!({ "session_title": "Mine" }));
        assert_eq!(
            event(Tool::Claude, &named, 1).unwrap().title.as_deref(),
            Some("Mine")
        );
        let frequent = payload("PreToolUse", json!({ "session_title": "Mine" }));
        assert_eq!(event(Tool::Claude, &frequent, 1).unwrap().title, None);
    }

    #[test]
    fn background_tasks_are_taken_by_kind_only() {
        let stop = json!({ "background_tasks": [
            { "id": "1", "type": "shell", "status": "running", "description": "SECRET", "command": "SECRET" },
            { "id": "2", "type": "subagent", "agent_type": "Explore", "description": "SECRET" },
            { "id": "3", "type": "monitor", "command": "SECRET" },
        ] });
        let e = event(Tool::Claude, &payload("Stop", stop), 1).unwrap();
        assert!(!serde_json::to_string(&e).unwrap().contains("SECRET"));
        let kinds: Vec<String> = e.tasks.unwrap().into_iter().map(|t| t.kind).collect();
        assert_eq!(kinds, ["shell", "monitor"]);
        // An empty list says that all ended; no list says nothing.
        let none = event(
            Tool::Claude,
            &payload("Stop", json!({ "background_tasks": [] })),
            1,
        );
        assert_eq!(none.unwrap().tasks, Some(Vec::new()));
        assert_eq!(
            event(Tool::Claude, &payload("Stop", json!({})), 1)
                .unwrap()
                .tasks,
            None
        );
    }

    #[test]
    fn a_command_sent_to_the_background_is_a_new_task() {
        let started = json!({ "tool_name": "Bash", "tool_response": { "backgroundTaskId": "b1", "stdout": "" } });
        let e = event(Tool::Claude, &payload("PostToolUse", started), 1).unwrap();
        assert_eq!(e.task.unwrap().id, "b1");
        let plain = json!({ "tool_name": "Bash", "tool_response": "text" });
        assert_eq!(
            event(Tool::Claude, &payload("PostToolUse", plain), 1)
                .unwrap()
                .task,
            None
        );
    }
}
