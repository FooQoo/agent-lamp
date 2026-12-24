//! The files that ship in the plugin: the scripts that fetch and run the program,
//! and the manifests of each tool.
#![cfg(unix)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::Value;

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn json(path: &str) -> Value {
    let text = std::fs::read_to_string(repository().join(path)).expect(path);
    serde_json::from_str(&text).expect(path)
}

fn sh(script: &str, dir: &Path) -> String {
    let out = Command::new("sh")
        .args(["-c", script])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{script}: {out:?}");
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

/// A copy of the plugin whose release is a small script instead of the program.
struct Plugin {
    dir: PathBuf,
}

impl Plugin {
    fn new(name: &str) -> Plugin {
        let dir = std::env::temp_dir().join(format!("agent lamp {name} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("release")).unwrap();
        let from = repository().join("plugins/agent-lamp");
        sh(&format!("/bin/cp -R '{}' plugin", from.display()), &dir);
        std::fs::write(
            dir.join("release/agent-lamp"),
            "#!/bin/sh\n[ \"$1\" = hook ] && cat > \"$AGENT_LAMP_HOME/got\"\necho \"ran $*\"\n",
        )
        .unwrap();
        let sums = sh(
            "chmod +x release/agent-lamp
             for t in aarch64-apple-darwin x86_64-apple-darwin; do
               tar -czf release/agent-lamp-9.9.9-$t.tar.gz -C release agent-lamp
               echo \"sha256_$(echo $t | tr - _)=$(shasum -a 256 release/agent-lamp-9.9.9-$t.tar.gz | cut -d ' ' -f 1)\"
             done",
            &dir,
        );
        std::fs::write(
            dir.join("plugin/release.conf"),
            format!("version=9.9.9\nurl=\n{sums}\n"),
        )
        .unwrap();
        Plugin { dir }
    }

    fn command(&self, script: &str, args: &[&str]) -> Command {
        let mut c = Command::new("sh");
        c.arg(self.dir.join("plugin/scripts").join(script))
            .args(args)
            .env("AGENT_LAMP_HOME", self.home())
            .env(
                "AGENT_LAMP_RELEASE_URL",
                format!(
                    "file://{}",
                    self.dir
                        .join("release")
                        .display()
                        .to_string()
                        .replace(' ', "%20")
                ),
            )
            .env_remove("AGENT_LAMP_BIN")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        c
    }

    fn run(&self, script: &str, args: &[&str], input: &str) -> Output {
        finish(self.command(script, args), input)
    }

    fn home(&self) -> PathBuf {
        self.dir.join("home")
    }

    fn installed(&self) -> bool {
        self.home().join("bin/9.9.9/agent-lamp").exists()
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.home().join("fetch.log")).unwrap_or_default()
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn finish(mut command: Command, input: &str) -> Output {
    let mut child = command.spawn().unwrap();
    // A script may end without reading its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn out(output: &Output) -> &str {
    std::str::from_utf8(&output.stdout).unwrap()
}

#[cfg(target_os = "macos")]
mod fetching {
    use super::*;

    #[test]
    fn the_first_command_fetches_the_program_and_runs_it() {
        let plugin = Plugin::new("first");
        assert_eq!(
            out(&plugin.run("agent-lamp", &["open", "--pair"], "")),
            "ran open --pair\n"
        );
        assert!(plugin.installed() && plugin.log().is_empty());
        // Nothing half-done stays, and the next run needs no download.
        assert!(!plugin.home().join("fetching").exists());
        std::fs::remove_dir_all(plugin.dir.join("release")).unwrap();
        assert_eq!(out(&plugin.run("agent-lamp", &["stop"], "")), "ran stop\n");
    }

    #[test]
    fn a_program_that_does_not_match_its_checksum_is_not_used() {
        let plugin = Plugin::new("checksum");
        sh(
            "for f in release/*.tar.gz; do echo x >> $f; done",
            &plugin.dir,
        );
        let output = plugin.run("agent-lamp", &["open"], "");
        assert!(!output.status.success() && !plugin.installed());
        assert!(
            plugin.log().contains("does not match its checksum"),
            "{}",
            plugin.log()
        );
        assert!(String::from_utf8_lossy(&output.stderr).contains("does not match"));
    }

    #[test]
    fn a_failed_download_and_a_missing_release_say_so() {
        let plugin = Plugin::new("offline");
        let mut offline = plugin.command("agent-lamp", &["open"]);
        offline.env("AGENT_LAMP_RELEASE_URL", "http://127.0.0.1:1");
        assert!(!finish(offline, "").status.success());
        assert!(plugin.log().contains("download failed"), "{}", plugin.log());
        let mut unreleased = plugin.command("agent-lamp", &["open"]);
        unreleased.env_remove("AGENT_LAMP_RELEASE_URL");
        assert!(!finish(unreleased, "").status.success());
        assert!(
            plugin.log().contains("not been released"),
            "{}",
            plugin.log()
        );
    }

    #[test]
    fn sessions_that_start_together_share_one_download() {
        let plugin = Plugin::new("together");
        let running: Vec<_> = (0..6)
            .map(|_| plugin.command("agent-lamp", &["open"]).spawn().unwrap())
            .collect();
        for child in running {
            assert_eq!(out(&child.wait_with_output().unwrap()), "ran open\n");
        }
        assert!(plugin.installed());
    }

    #[test]
    fn a_new_session_fetches_then_reports_itself() {
        let plugin = Plugin::new("session");
        let output = plugin.run("session-start", &["codex"], "{\"payload\":1}");
        assert_eq!(out(&output), "ran hook --agent codex\n");
        let got = std::fs::read_to_string(plugin.home().join("got")).unwrap();
        assert_eq!(got, "{\"payload\":1}");
    }

    #[test]
    fn after_a_failure_new_sessions_wait_before_trying_again() {
        let plugin = Plugin::new("backoff");
        std::fs::create_dir_all(plugin.home()).unwrap();
        std::fs::write(plugin.home().join("fetch.log"), "failed\n").unwrap();
        assert!(plugin.run("session-start", &[], "{}").status.success());
        assert!(!plugin.installed());
        sh("touch -t 200001010000 home/fetch.log", &plugin.dir);
        assert!(plugin.run("session-start", &[], "{}").status.success());
        assert!(plugin.installed());
    }

    #[test]
    fn antigravity_gets_json_back_whatever_happens() {
        let plugin = Plugin::new("agy");
        let event = "{\"hookEventName\":\"Stop\"}";
        // Without the program, and then with one that prints.
        assert_eq!(out(&plugin.run("agy-hook", &[], event)), "{}\n");
        assert!(!plugin.installed());
        plugin.run("agent-lamp", &["open"], "");
        assert_eq!(out(&plugin.run("agy-hook", &[], event)), "{}\n");
        assert_eq!(
            std::fs::read_to_string(plugin.home().join("got")).unwrap(),
            event
        );
    }
}

#[test]
fn a_hook_without_the_program_is_silent_and_succeeds() {
    let plugin = Plugin::new("hook");
    let output = plugin.run("agent-lamp", &["hook", "--agent", "claude"], "{}");
    assert!(output.status.success());
    assert!(
        output.stdout.is_empty() && output.stderr.is_empty(),
        "{output:?}"
    );
    assert!(!plugin.installed());
}

#[test]
fn every_manifest_is_at_the_version_of_the_program() {
    let version = env!("CARGO_PKG_VERSION");
    for tool in ["claude", "codex", "antigravity"] {
        let path = format!("plugins/agent-lamp/.{tool}-plugin/plugin.json");
        assert_eq!(json(&path)["version"], version, "{path}");
    }
    let conf =
        std::fs::read_to_string(repository().join("plugins/agent-lamp/release.conf")).unwrap();
    assert!(
        conf.contains(&format!("\nversion={version}\n")),
        "run scripts/package.sh"
    );
}

/// The commands of every hook, as one text each: the program with its arguments.
fn commands(value: &Value, found: &mut Vec<(String, bool)>) {
    match value {
        Value::Object(map) if map.contains_key("command") => {
            let mut text = map["command"].as_str().unwrap().to_owned();
            for arg in map
                .get("args")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                text = format!("{text} {}", arg.as_str().unwrap());
            }
            found.push((text, map.get("async") == Some(&Value::Bool(true))));
        }
        Value::Object(map) => map.values().for_each(|v| commands(v, found)),
        Value::Array(list) => list.iter().for_each(|v| commands(v, found)),
        _ => {}
    }
}

#[test]
fn every_hook_runs_a_script_that_exists() {
    for path in ["hooks/hooks.json", "hooks/codex.json", "hooks.json"] {
        let mut found = Vec::new();
        commands(&json(&format!("plugins/agent-lamp/{path}")), &mut found);
        assert!(found.len() >= 5, "{path}");
        for (command, _) in found {
            let script = command.split("/scripts/").nth(1).expect(&command);
            let script = script.split(['"', ' ']).next().unwrap();
            assert!(
                repository()
                    .join("plugins/agent-lamp/scripts")
                    .join(script)
                    .exists(),
                "{command}"
            );
        }
    }
}

#[test]
fn claude_code_never_waits_for_a_hook() {
    let mut found = Vec::new();
    commands(&json("plugins/agent-lamp/hooks/hooks.json"), &mut found);
    assert!(found.iter().all(|(_, background)| *background));
}

#[test]
fn the_page_app_and_worker_name_files_that_exist() {
    let manifest = json("web/manifest.webmanifest");
    for icon in manifest["icons"].as_array().unwrap() {
        let file = icon["src"].as_str().unwrap().trim_start_matches('/');
        assert!(repository().join("web").join(file).exists(), "{file}");
    }
}
