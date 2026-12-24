//! `agent-lamp skills`: the instructions of the plugin's skill. The plugin holds
//! only a thin entry that runs this, so the text always matches the program.

const MAIN: &str = include_str!("main.md");

/// `launcher` is the plugin's script that ran this program, if one did. Running
/// it again keeps the commands the same across updates.
pub fn render(launcher: Option<&str>) -> String {
    let command = match launcher {
        Some(path) if path.ends_with(".ps1") => {
            format!("powershell -NoProfile -ExecutionPolicy Bypass -File \"{path}\"")
        }
        Some(path) => format!("sh \"{path}\""),
        None => "agent-lamp".to_owned(),
    };
    MAIN.replace("{command}", &command)
}

#[cfg(test)]
mod tests {
    use super::render;

    #[test]
    fn the_commands_can_be_run_as_they_are_shown() {
        let text = render(Some("/a b/agent-lamp"));
        assert!(text.contains("`sh \"/a b/agent-lamp\" open --pair`"));
        assert!(!text.contains('{'));
    }

    #[test]
    fn on_windows_without_a_unix_shell_powershell_runs_them() {
        let text = render(Some(r"C:\a b\agent-lamp.ps1"));
        assert!(
            text.contains(r#"-File "C:\a b\agent-lamp.ps1" stop`"#),
            "{text}"
        );
    }

    #[test]
    fn without_a_launcher_the_plain_command_is_named() {
        assert!(render(None).contains("`agent-lamp open`"));
    }
}
