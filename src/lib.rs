//! agent-lamp: a status board for coding agent sessions.
//!
//! Layers, top to bottom; a module uses only the layers below it
//! (`tests/module_directions.rs` enforces this):
//!
//! - entrances: `cli`, `server`, `agent`, and their helpers `autostart` and `skills`
//! - `domain`: events and the rules of the board, no I/O
//! - `foundation`: settings, clock, locks, the local HTTP client

pub mod agent;
pub mod autostart;
pub mod cli;
pub mod domain;
pub mod foundation;
pub mod server;
pub mod skills;
