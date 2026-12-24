//! Claude Code hook payloads. Only metadata leaves this module: no prompt,
//! message, command, or other tool input.

use serde_json::Value;

use super::{Report, title};
use crate::domain::{Event, State, Subagent, SubagentStatus};

fn field<'a>(payload: &'a Value, key: &str) -> Option<&'a str> {
    payload.get(key)?.as_str().filter(|v| !v.is_empty())
}

pub(super) fn report(payload: &Value, at: u64) -> Report {
    let name = field(payload, "hook_event_name").unwrap_or_default();
    Report {
        event: event(payload, at),
        // Claude Code waits for Interrupt hooks and gives SessionEnd little time.
        may_start: !matches!(name, "Interrupt" | "SessionEnd"),
        settings_are_current: name == "SessionStart",
    }
}

fn event(payload: &Value, at: u64) -> Option<Event> {
    let name = field(payload, "hook_event_name")?;
    let mut event = Event {
        source: "claude-code".into(),
        session: field(payload, "session_id")?.into(),
        project: Some(project(field(payload, "cwd").unwrap_or_default())),
        agent: field(payload, "agent_id").map(Into::into),
        at: Some(at),
        ..Event::default()
    };
    if let "SubagentStart" | "SubagentStop" = name {
        // Claude Code's own helpers (prompt suggestions, /btw) have no type.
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
    let (state, detail) = state(name, payload)?;
    event.state = Some(state);
    event.detail = detail;
    // Tool events are frequent, and the board remembers the name.
    if !matches!(name, "PreToolUse" | "PostToolUse" | "PostToolUseFailure") {
        event.title = field(payload, "session_title")
            .map(Into::into)
            .or_else(|| title::from_transcript(field(payload, "transcript_path")?));
    }
    Some(event)
}

fn state(name: &str, payload: &Value) -> Option<(State, Option<String>)> {
    let waiting = |what: &str| Some((State::Waiting, Some(what.to_owned())));
    let working = |what: String| Some((State::Working, Some(what)));
    match name {
        "UserPromptSubmit" | "PostToolUse" | "PostToolUseFailure" | "PermissionDenied" => {
            working("考え中".into())
        }
        "PreToolUse" => match field(payload, "tool_name") {
            Some("AskUserQuestion") => waiting("質問への返事待ち"),
            Some("ExitPlanMode") => waiting("計画の承認待ち"),
            _ => working(tool(payload)),
        },
        "PermissionRequest" => waiting(&match field(payload, "tool_name") {
            Some("AskUserQuestion") => "質問への返事待ち".into(),
            Some("ExitPlanMode") => "計画の承認待ち".into(),
            _ => format!("{} の許可待ち", tool(payload)),
        }),
        "Notification" => match field(payload, "notification_type")? {
            "permission_prompt" => Some((State::Waiting, None)),
            "elicitation_dialog" | "elicitation_url_dialog" => waiting("入力待ち"),
            "agent_needs_input" => waiting("返事待ち"),
            _ => None,
        },
        "Elicitation" => waiting("MCPの入力待ち"),
        "Stop" => Some((State::Done, Some("完了".into()))),
        "Interrupt" => Some((State::Done, Some("中断".into()))),
        "StopFailure" => waiting(&format!(
            "エラーで停止: {}",
            field(payload, "error").unwrap_or("unknown")
        )),
        "SessionEnd" => Some((State::Ended, None)),
        _ => None,
    }
}

fn tool(payload: &Value) -> String {
    match field(payload, "tool_name") {
        Some(name) => match name.strip_prefix("mcp__") {
            Some(rest) => format!("MCP {}", rest.split("__").next().unwrap_or_default()),
            None => name.to_owned(),
        },
        None => "ツール".into(),
    }
}

/// The folder's name. A Claude Code worktree counts as its repository.
fn project(cwd: &str) -> String {
    let cwd = cwd.replace('\\', "/");
    let repository = cwd.split("/.claude/worktrees/").next().unwrap_or_default();
    let name = repository.rsplit('/').find(|part| !part.is_empty());
    name.unwrap_or("unknown").to_owned()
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

    fn detail(name: &str, extra: Value) -> (State, String) {
        let e = event(&payload(name, extra), 1).unwrap();
        (e.state.unwrap(), e.detail.unwrap_or_default())
    }

    #[test]
    fn names_what_the_chat_waits_for() {
        let request = |tool: &str| detail("PermissionRequest", json!({ "tool_name": tool }));
        assert_eq!(request("Bash"), (State::Waiting, "Bash の許可待ち".into()));
        assert_eq!(request("AskUserQuestion").1, "質問への返事待ち");
        assert_eq!(request("mcp__pencil__execute").1, "MCP pencil の許可待ち");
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
            let e = event(&payload(name, secret.clone()), 1).expect(name);
            let sent = serde_json::to_string(&e).unwrap();
            assert!(!sent.contains("SECRET"), "{name}: {sent}");
            assert_eq!(e.project.as_deref(), Some("app"));
        }
    }

    #[test]
    fn ignores_idle_notices_and_internal_agents() {
        let idle = json!({ "notification_type": "idle_prompt" });
        assert!(event(&payload("Notification", idle), 1).is_none());
        let internal = json!({ "agent_id": "a", "agent_type": "" });
        assert!(event(&payload("SubagentStart", internal), 1).is_none());
    }

    #[test]
    fn events_the_agent_waits_for_never_start_the_server() {
        let may = |name: &str| report(&payload(name, json!({})), 1).may_start;
        assert!(!may("Interrupt") && !may("SessionEnd"));
        assert!(may("SessionStart") && may("Stop"));
    }
}
