# Maps a Claude Code hook payload (stdin) to an agent-lamp event.
# Only metadata leaves this filter: no prompt text, messages, commands or tool input.
# $title (the chat's name) is looked up by claude-code.sh.
def project:
  (.cwd // "")
  | sub("/\\.claude/worktrees/.*$"; "")
  | split("/") | map(select(. != "")) | (last // "unknown");

def tool:
  (.tool_name // "ツール")
  | if startswith("mcp__") then "MCP " + (split("__")[1] // "") else . end;

. as $e
| .hook_event_name as $ev
| ( if $ev == "UserPromptSubmit" then {state: "working", detail: "考え中"}
    elif $ev == "PreToolUse" then
      if .tool_name == "AskUserQuestion" then {state: "waiting", detail: "質問への返事待ち"}
      elif .tool_name == "ExitPlanMode" then {state: "waiting", detail: "計画の承認待ち"}
      else {state: "working", detail: tool} end
    elif $ev == "PostToolUse" or $ev == "PostToolUseFailure" or $ev == "PermissionDenied" then
      {state: "working", detail: "考え中"}
    elif $ev == "PermissionRequest" then {state: "waiting", detail: (tool + " の許可待ち")}
    elif $ev == "Notification" then
      (.notification_type // "") as $t
      | if $t == "permission_prompt" then {state: "waiting", detail: null}
        elif $t == "elicitation_dialog" or $t == "elicitation_url_dialog" then {state: "waiting", detail: "入力待ち"}
        elif $t == "agent_needs_input" then {state: "waiting", detail: "返事待ち"}
        else empty end
    elif $ev == "Elicitation" then {state: "waiting", detail: "MCPの入力待ち"}
    elif $ev == "Stop" then {state: "done", detail: "完了"}
    elif $ev == "StopFailure" then {state: "waiting", detail: ("エラーで停止: " + (.error // "unknown"))}
    elif $ev == "Interrupt" then {state: "done", detail: "中断"}
    elif $ev == "SessionEnd" then {state: "ended", detail: null}
    # subagents: internal agents (prompt suggestions, /btw) have an empty agent_type and are skipped
    elif ($ev == "SubagentStart" or $ev == "SubagentStop") and ((.agent_type // "") != "") then
      {state: null, detail: null,
       subagent: {id: .agent_id, type: .agent_type, status: (if $ev == "SubagentStart" then "running" else "stopped" end)}}
    else empty end )
| {source: "claude-code", session: $e.session_id, project: ($e | project),
   title: (if $title == "" then null else $title end),
   state, detail, subagent, agent: ($e.agent_id // null), at: (now * 1000 | floor)}
