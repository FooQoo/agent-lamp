//! `agent-lamp skills`: the instructions of the plugin's skill. The plugin holds
//! only a thin entry that runs this, so the text always matches the program.

const MAIN: &str = include_str!("main.md");

/// `launcher` is the plugin's script that ran this program, if one did. Running
/// it again keeps the commands the same across updates and tools.
pub fn render(launcher: Option<&str>) -> String {
    let command = match launcher {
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
    fn without_a_launcher_the_plain_command_is_named() {
        assert!(render(None).contains("`agent-lamp open`"));
    }
}
