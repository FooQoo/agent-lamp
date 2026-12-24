//! What the board knows and how events change it. No I/O and no clock: the
//! caller passes the time in.

mod board;
mod event;

pub use board::{Board, SUBAGENT_QUIET_MS, Snapshot};
pub use event::{Event, Reason, State, Subagent, SubagentStatus, Task};
