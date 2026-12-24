//! Where things live and what the user chose.

use std::path::PathBuf;

use super::files;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_PORT: u16 = 47615;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// localhost only: receives events and shows the board on this machine.
    pub port: u16,
    /// Show a read-only board on the home network, on `port + 1`.
    pub lan: bool,
    pub data_dir: PathBuf,
}

impl Settings {
    /// `AGENT_LAMP_*` first, then the plugin's option, then the last known choice.
    /// Commands run outside a hook do not receive the plugin's option.
    pub fn load() -> Settings {
        Self::from_env(&|name| std::env::var(name).ok())
    }

    fn from_env(env: &dyn Fn(&str) -> Option<String>) -> Settings {
        let env = |name: &str| env(name).filter(|v| !v.trim().is_empty());
        let data_dir = env("AGENT_LAMP_HOME").map_or_else(
            || {
                PathBuf::from(
                    env("HOME")
                        .or_else(|| env("USERPROFILE"))
                        .unwrap_or_default(),
                )
                .join(".config/agent-lamp")
            },
            PathBuf::from,
        );
        let port = env("AGENT_LAMP_PORT")
            .and_then(|v| v.trim().parse().ok())
            .filter(|p| (1..u16::MAX).contains(p))
            .unwrap_or(DEFAULT_PORT);
        let lan = env("AGENT_LAMP_LAN")
            .or_else(|| env("CLAUDE_PLUGIN_OPTION_LAN_BOARD"))
            .or_else(|| std::fs::read_to_string(data_dir.join("lan")).ok())
            .is_some_and(|v| matches!(v.trim(), "1" | "true"));
        Settings {
            port,
            lan,
            data_dir,
        }
    }

    pub fn lan_port(&self) -> u16 {
        self.port + 1
    }

    /// Keep the choice for commands that run without the plugin's options.
    pub fn remember_lan(&self) {
        let path = self.data_dir.join("lan");
        let value: &[u8] = if self.lan { b"1\n" } else { b"0\n" };
        if std::fs::read(&path).ok().as_deref() != Some(value) {
            let _ = files::write(&path, value);
        }
    }
}

/// Whether version `a` is newer than `b`. Unreadable versions are never newer.
pub fn is_newer(a: &str, b: &str) -> bool {
    fn parts(v: &str) -> Option<Vec<u32>> {
        v.split('.').map(|p| p.parse().ok()).collect()
    }
    matches!((parts(a), parts(b)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_number() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(!is_newer("0.9.9", "0.9.9"));
        assert!(!is_newer("nonsense", "0.1.0"));
    }

    #[test]
    fn the_plugin_option_turns_the_network_board_on() {
        let env = |name: &str| match name {
            "HOME" => Some("/nonexistent".to_string()),
            "CLAUDE_PLUGIN_OPTION_LAN_BOARD" => Some("true".to_string()),
            _ => None,
        };
        let settings = Settings::from_env(&env);
        assert!(settings.lan);
        assert_eq!(settings.port, DEFAULT_PORT);
        assert!(!Settings::from_env(&|n| (n == "HOME").then(|| "/nonexistent".into())).lan);
    }
}
