use serde::{Deserialize, Serialize};

/// The common event every agent sends, whatever tool it comes from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Event {
    /// The tool, such as `claude-code`.
    pub source: String,
    pub session: String,
    pub project: Option<String>,
    /// The chat's name. May be sent only now and then; the board keeps the last one.
    pub title: Option<String>,
    pub state: Option<State>,
    /// A short label such as a tool name. Never conversation text or tool input.
    pub detail: Option<String>,
    /// A subagent that started or stopped.
    pub subagent: Option<Subagent>,
    /// The subagent this event happened in.
    pub agent: Option<String>,
    /// When it happened, in Unix milliseconds. Orders events that arrive out of order.
    pub at: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Working,
    Waiting,
    Done,
    Ended,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Subagent {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub status: SubagentStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SubagentStatus {
    Running,
    Stopped,
}
