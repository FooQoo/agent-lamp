//! The files that ship in the plugin: the scripts that fetch and run the program,
//! and the manifests.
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
        let plugin = Plugin::without_release(name);
        plugin.release("9.9.9");
        plugin
    }

    fn without_release(name: &str) -> Plugin {
        let dir = std::env::temp_dir().join(format!("agent lamp {name} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("release")).unwrap();
        let from = repository().join("plugins/agent-lamp");
        sh(&format!("/bin/cp -R '{}' plugin", from.display()), &dir);
        Plugin { dir }
    }

    /// Puts out a release whose program says its version and what it was asked to do.
    fn release(&self, version: &str) {
        let program = "#!/bin/sh\n[ \"$1\" = hook ] && cat > \"$AGENT_LAMP_HOME/got\"\necho \"VERSION ran $*\"\n";
        std::fs::write(
            self.dir.join("release/agent-lamp"),
            program.replace("VERSION", version),
        )
        .unwrap();
        let script = "chmod +x release/agent-lamp
             { echo version=VERSION
             for t in aarch64-apple-darwin x86_64-apple-darwin aarch64-unknown-linux-musl x86_64-unknown-linux-musl; do
               tar -czf release/agent-lamp-VERSION-$t.tar.gz -C release agent-lamp
               echo \"sha256_$(echo $t | tr - _)=$(shasum -a 256 release/agent-lamp-VERSION-$t.tar.gz | cut -d ' ' -f 1)\"
             done; } > release/release.conf";
        sh(&script.replace("VERSION", version), &self.dir);
    }

    /// Lets a day pass since the scripts looked for a newer release.
    fn a_day_later(&self) {
        sh("touch -t 200001010000 home/release.conf", &self.dir);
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

mod fetching {
    use super::*;

    #[test]
    fn the_first_command_fetches_the_program_and_runs_it() {
        let plugin = Plugin::new("first");
        assert_eq!(
            out(&plugin.run("agent-lamp", &["open", "--pair"], "")),
            "9.9.9 ran open --pair\n"
        );
        assert!(plugin.installed() && plugin.log().is_empty());
        // Nothing half-done stays, and the next run needs no download.
        assert!(!plugin.home().join("fetching").exists());
        std::fs::remove_dir_all(plugin.dir.join("release")).unwrap();
        assert_eq!(
            out(&plugin.run("agent-lamp", &["stop"], "")),
            "9.9.9 ran stop\n"
        );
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
    fn a_failed_download_and_an_unusable_release_say_so() {
        let plugin = Plugin::new("offline");
        let mut offline = plugin.command("agent-lamp", &["open"]);
        offline.env("AGENT_LAMP_RELEASE_URL", "http://127.0.0.1:1");
        assert!(!finish(offline, "").status.success());
        assert!(plugin.log().contains("download failed"), "{}", plugin.log());
        for (conf, why) in [
            ("version=9.9.9\n", "has no build for"),
            ("<html>", "cannot be read"),
            ("version=../..\n", "cannot be read"),
            ("version=..\n", "cannot be read"),
        ] {
            std::fs::write(plugin.dir.join("release/release.conf"), conf).unwrap();
            assert!(!plugin.run("agent-lamp", &["open"], "").status.success());
            assert!(plugin.log().contains(why), "{}", plugin.log());
        }
        assert!(!plugin.installed());
    }

    #[test]
    fn a_new_session_moves_to_a_newer_release_once_a_day() {
        let plugin = Plugin::new("newer");
        let session = || out(&plugin.run("session-start", &[], "{}")).to_owned();
        assert_eq!(session(), "9.9.9 ran hook --agent claude\n");
        plugin.release("10.0.0");
        assert_eq!(session(), "9.9.9 ran hook --agent claude\n");
        plugin.a_day_later();
        // Only a new session looks; the hooks in between stay quick.
        assert_eq!(
            out(&plugin.run("agent-lamp", &["stop"], "")),
            "9.9.9 ran stop\n"
        );
        assert_eq!(session(), "10.0.0 ran hook --agent claude\n");
        assert_eq!(
            out(&plugin.run("agent-lamp", &["stop"], "")),
            "10.0.0 ran stop\n"
        );
    }

    #[test]
    fn a_newer_release_that_cannot_be_used_changes_nothing() {
        let plugin = Plugin::new("bad");
        plugin.run("session-start", &[], "{}");
        plugin.release("10.0.0");
        sh(
            "for f in release/*10.0.0*.tar.gz; do echo x >> $f; done",
            &plugin.dir,
        );
        plugin.a_day_later();
        let output = plugin.run("session-start", &[], "{}");
        assert_eq!(out(&output), "9.9.9 ran hook --agent claude\n");
        assert!(plugin.log().contains("does not match its checksum"));
        assert!(!plugin.home().join("bin/10.0.0").exists());
        assert!(!plugin.home().join("fetching").exists());
    }

    #[test]
    fn sessions_that_start_together_share_one_download() {
        let plugin = Plugin::new("together");
        let running: Vec<_> = (0..6)
            .map(|_| plugin.command("agent-lamp", &["open"]).spawn().unwrap())
            .collect();
        for child in running {
            assert_eq!(out(&child.wait_with_output().unwrap()), "9.9.9 ran open\n");
        }
        assert!(plugin.installed());
    }

    #[test]
    fn a_new_session_fetches_then_reports_itself() {
        let plugin = Plugin::new("session");
        let output = plugin.run("session-start", &["codex"], "{\"payload\":1}");
        assert_eq!(out(&output), "9.9.9 ran hook --agent codex\n");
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

/// Codex runs the hooks of a plugin only after the user trusted it, and wants that again
/// when any of its files changes. Until then the cards of Codex silently stop. So the
/// plugin stays as it is, and what changes goes into the program.
#[test]
fn the_plugin_changes_only_on_purpose() {
    const VERSION: &str = "1.0.0";
    const FILES: &str = "5ab8cb9176e6a680";
    let list = "git ls-files -- plugins/agent-lamp | LC_ALL=C sort | tr '\\n' '\\0'";
    let files = sh(
        &format!("{list} | xargs -0 shasum -a 256 | shasum -a 256 | cut -c 1-16"),
        repository(),
    );
    let versions = ["claude", "codex"].map(|tool| {
        json(&format!("plugins/agent-lamp/.{tool}-plugin/plugin.json"))["version"].clone()
    });
    assert_eq!(
        (versions, files.as_str()),
        ([VERSION.into(), VERSION.into()], FILES),
        "The plugin's files changed. If that is worth asking everyone who uses Codex to trust \
         it again, raise its version in both manifests and put both values here."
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
    for file in ["hooks.json", "codex.json"] {
        let mut found = Vec::new();
        commands(
            &json(&format!("plugins/agent-lamp/hooks/{file}")),
            &mut found,
        );
        assert!(found.len() >= 5, "{file}");
        for (command, _) in found {
            let script = command.split("/scripts/").nth(1).expect(&command);
            let script = script.split(['"', ' ']).next().unwrap();
            let scripts = repository().join("plugins/agent-lamp/scripts");
            assert!(scripts.join(script).exists(), "{command}");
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
