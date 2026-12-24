//! Runs the commands of the hook files as Claude Code and Codex run them, in every
//! shell they may use, with the real program behind a download.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// One at a time, see `end_to_end.rs`.
static ALONE: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug)]
#[allow(clippy::enum_variant_names)] // PowerShell is its name
enum Shell {
    /// `sh -c`, and Git Bash on Windows.
    Unix,
    /// Windows PowerShell or PowerShell 7, without a Unix shell in reach.
    #[cfg(windows)]
    PowerShell(&'static str),
    #[cfg(windows)]
    Cmd,
}

impl Shell {
    fn command(self, line: &str) -> Command {
        match self {
            #[cfg(unix)]
            Shell::Unix => {
                let mut c = Command::new("sh");
                c.args(["-c", line]);
                c
            }
            #[cfg(windows)]
            Shell::Unix => {
                let mut c = Command::new(r"C:\Program Files\Git\bin\bash.exe");
                c.args(["-c", line]);
                c
            }
            #[cfg(windows)]
            Shell::PowerShell(program) => {
                let mut c = Command::new(program);
                c.args(["-NoProfile", "-NonInteractive", "-Command", line]);
                // Agents are not started from PowerShell 7, as these tests may be.
                c.env_remove("PSModulePath");
                without_unix_shell(&mut c);
                c
            }
            #[cfg(windows)]
            Shell::Cmd => {
                use std::os::windows::process::CommandExt;
                let mut c = Command::new("cmd.exe");
                c.arg("/C").raw_arg(format!("\"{line}\""));
                without_unix_shell(&mut c);
                c
            }
        }
    }
}

#[cfg(windows)]
fn without_unix_shell(command: &mut Command) {
    let path = std::env::var("PATH").unwrap();
    let kept: Vec<&str> = path
        .split(';')
        .filter(|part| !Path::new(part).join("sh.exe").exists())
        .collect();
    command.env("PATH", kept.join(";"));
}

/// The plugin with a release of its own, served on a local port.
struct Installed {
    dir: PathBuf,
    port: u16,
    release: u16,
    done: Arc<AtomicBool>,
}

fn target() -> String {
    let system = match std::env::consts::OS {
        "macos" => "apple-darwin",
        "windows" => "pc-windows-msvc",
        _ => "unknown-linux-musl",
    };
    format!("{}-{system}", std::env::consts::ARCH)
}

fn succeed(command: &mut Command) -> String {
    let out = command.output().unwrap();
    assert!(out.status.success(), "{command:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        if from.is_dir() {
            copy(&from, &to);
        } else {
            std::fs::copy(&from, &to).unwrap();
        }
    }
}

fn program_exists(folder: &Path) -> bool {
    folder
        .join(format!("agent-lamp{}", std::env::consts::EXE_SUFFIX))
        .exists()
}

/// Puts out a release with the program in `folder`.
fn put_out(folder: &Path, version: &str, program: &str) {
    let archive = format!("agent-lamp-{version}-{}.tar.gz", target());
    let tar = if cfg!(windows) {
        r"C:\Windows\System32\tar.exe"
    } else {
        "tar"
    };
    succeed(
        Command::new(tar)
            .args(["-czf", &archive, program])
            .current_dir(folder),
    );
    let hash = if cfg!(windows) {
        let script = format!("(Get-FileHash '{archive}').Hash.ToLower()");
        succeed(
            Command::new("powershell")
                .args(["-NoProfile", "-Command", &script])
                .env_remove("PSModulePath")
                .current_dir(folder),
        )
    } else {
        succeed(
            Command::new("shasum")
                .args(["-a", "256", &archive])
                .current_dir(folder),
        )
    };
    let hash = hash.split_whitespace().next().unwrap();
    let key = target().replace('-', "_");
    let mut conf = format!("version={version}\nsha256_{key}={hash}\n");
    // Git Bash on an ARM computer is an emulated program and asks for this one.
    if cfg!(all(windows, target_arch = "aarch64")) {
        let other = archive.replace("aarch64", "x86_64");
        std::fs::copy(folder.join(&archive), folder.join(other)).unwrap();
        conf += &format!("sha256_x86_64_pc_windows_msvc={hash}\n");
    }
    std::fs::write(folder.join("release.conf"), conf).unwrap();
}

impl Installed {
    fn new(name: &str) -> Installed {
        let dir = std::env::temp_dir().join(format!("lamp hooks {name} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        copy(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("plugins/agent-lamp"),
            &dir.join("plugin"),
        );
        let release = dir.join("release");
        std::fs::create_dir_all(&release).unwrap();
        let program = format!("agent-lamp{}", std::env::consts::EXE_SUFFIX);
        std::fs::copy(env!("CARGO_BIN_EXE_agent-lamp"), release.join(&program)).unwrap();
        put_out(&release, "9.9.9", &program);

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let served = listener.local_addr().unwrap().port();
        let done = Arc::new(AtomicBool::new(false));
        let stop = done.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                if stop.load(Ordering::Relaxed) {
                    return;
                }
                serve(stream, &release);
            }
        });
        let free = |p: u16| TcpListener::bind(("127.0.0.1", p)).is_ok();
        let first = 18_000 + (std::process::id() % 100) as u16 * 10;
        let port = (first..first + 1000)
            .find(|p| free(*p) && free(p + 1))
            .unwrap();
        Installed {
            dir,
            port,
            release: served,
            done,
        }
    }

    fn environment(&self, command: &mut Command) {
        let root = self.dir.join("plugin");
        command
            .env("CLAUDE_PLUGIN_ROOT", &root)
            .env("PLUGIN_ROOT", &root)
            .env("AGENT_LAMP_HOME", self.dir.join("home"))
            .env("AGENT_LAMP_PORT", self.port.to_string())
            .env("AGENT_LAMP_NO_BROWSER", "1")
            .env(
                "AGENT_LAMP_RELEASE_URL",
                format!("http://127.0.0.1:{}", self.release),
            )
            .env_remove("AGENT_LAMP_BIN")
            .env_remove("AGENT_LAMP_LAN")
            .env_remove("CLAUDE_PLUGIN_OPTION_LAN_BOARD");
    }

    /// Runs the hook of `event`, reads its output to the end, and checks its silence.
    fn hook(&self, file: &str, shell: Shell, event: &str, more: Value) {
        let path = self.dir.join("plugin/hooks").join(file);
        let hooks: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let hook = &hooks["hooks"][event][0]["hooks"][0];
        let codex = file == "codex.json";
        let line = match hook["commandWindows"].as_str() {
            Some(line) if cfg!(windows) => line,
            _ => hook["command"].as_str().unwrap(),
        };
        let root = self.dir.join("plugin").display().to_string();
        let line = if codex {
            line.replace("${PLUGIN_ROOT}", &root)
        } else if format!("{shell:?}").starts_with("PowerShell") {
            line.replace("${CLAUDE_PLUGIN_ROOT}", "${env:CLAUDE_PLUGIN_ROOT}")
        } else {
            line.replace("${CLAUDE_PLUGIN_ROOT}", &root.replace('\\', "/"))
        };
        let mut payload = json!({ "hook_event_name": event, "session_id": "s", "cwd": "/x/設定 é", "tool_name": "Bash" });
        for (key, value) in more.as_object().unwrap() {
            payload[key] = value.clone();
        }
        let mut command = shell.command(&line);
        self.environment(&mut command);
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(payload.to_string().as_bytes())
            .unwrap();
        // Reads the output to its end: a server that kept the pipe would hang here.
        let start = Instant::now();
        let out = child.wait_with_output().unwrap();
        println!("{file} {event} in {shell:?}: {:?}", start.elapsed());
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "{event}: {:?}",
            start.elapsed()
        );
        assert!(out.status.success(), "{event} in {shell:?}: {out:?}");
        assert!(
            out.stdout.is_empty() && out.stderr.is_empty(),
            "{event} in {shell:?}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn cards(&self) -> Vec<Value> {
        let Ok(mut stream) = TcpStream::connect(("127.0.0.1", self.port)) else {
            let read = |name: &str| std::fs::read_to_string(self.dir.join("home").join(name));
            panic!(
                "no board: {:?} {:?} {:?} {:?}",
                std::fs::read_to_string(self.dir.join("home/release.conf")),
                std::fs::read_dir(self.dir.join("home/bin/9.9.9"))
                    .map(|d| d.flatten().map(|e| e.file_name()).collect::<Vec<_>>()),
                read("fetch.log"),
                read("server.log")
            );
        };
        write!(
            stream,
            "GET /v1/sessions HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
            self.port
        )
        .unwrap();
        let mut text = String::new();
        stream.read_to_string(&mut text).unwrap();
        let body = text.split_once("\r\n\r\n").unwrap().1;
        let answer: Value = serde_json::from_str(body).unwrap();
        answer["sessions"].as_array().unwrap().clone()
    }

    fn goes_through_a_session(&self, file: &str, shell: Shell) {
        self.hook(file, shell, "SessionStart", json!({ "source": "startup" }));
        self.hook(file, shell, "UserPromptSubmit", json!({}));
        let cards = self.cards();
        assert_eq!(
            (&cards[0]["project"], &cards[0]["state"]),
            (&json!("設定 é"), &json!("working")),
            "{shell:?}"
        );
        self.hook(file, shell, "PermissionRequest", json!({}));
        assert_eq!(self.cards()[0]["state"], "waiting", "{shell:?}");
        self.hook(file, shell, "Stop", json!({}));
        assert_eq!(self.cards()[0]["state"], "done", "{shell:?}");
        self.hook(file, shell, "SessionEnd", json!({}));
        assert!(self.cards().is_empty(), "{shell:?}");
    }

    /// A day later there is a newer release, and the next session moves to it.
    fn updates(&self, file: &str, shell: Shell) {
        let program = format!("agent-lamp{}", std::env::consts::EXE_SUFFIX);
        put_out(&self.dir.join("release"), "9.9.10", &program);
        let conf = self.dir.join("home/release.conf");
        let yesterday = std::time::SystemTime::now() - Duration::from_secs(25 * 3600);
        std::fs::File::options()
            .write(true)
            .open(&conf)
            .unwrap()
            .set_modified(yesterday)
            .unwrap();
        self.hook(file, shell, "SessionStart", json!({ "source": "startup" }));
        let conf = std::fs::read_to_string(conf).unwrap();
        assert!(conf.starts_with("version=9.9.10"), "{shell:?}: {conf}");
        assert!(program_exists(&self.dir.join("home/bin/9.9.10")));
        self.hook(file, shell, "Stop", json!({}));
        assert_eq!(self.cards()[0]["state"], "done", "{shell:?}");
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        let _ = Command::new(env!("CARGO_BIN_EXE_agent-lamp"))
            .arg("stop")
            .env("AGENT_LAMP_HOME", self.dir.join("home"))
            .env("AGENT_LAMP_PORT", self.port.to_string())
            .output();
        self.done.store(true, Ordering::Relaxed);
        let _ = TcpStream::connect(("127.0.0.1", self.release));
        std::thread::sleep(Duration::from_millis(300));
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn serve(mut stream: TcpStream, folder: &Path) {
    let mut request = [0; 2048];
    let n = stream.read(&mut request).unwrap_or(0);
    let request = String::from_utf8_lossy(&request[..n]).into_owned();
    let name = request.split([' ', '/']).nth(2).unwrap_or_default();
    let (status, body) = match std::fs::read(folder.join(name)) {
        Ok(body) => ("200 OK", body),
        Err(_) => ("404 Not Found", Vec::new()),
    };
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(&body);
}

fn claude_shells() -> Vec<Shell> {
    vec![
        Shell::Unix,
        #[cfg(windows)]
        Shell::PowerShell("powershell.exe"),
        #[cfg(windows)]
        Shell::PowerShell("pwsh.exe"),
    ]
}

#[test]
fn claude_code_hooks_work_in_every_shell() {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    for (i, shell) in claude_shells().into_iter().enumerate() {
        // Each shell downloads the program itself.
        let plugin = Installed::new(&format!("claude {i}"));
        plugin.goes_through_a_session("hooks.json", shell);
        plugin.updates("hooks.json", shell);
    }
}

#[test]
fn codex_hooks_work() {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    #[cfg(windows)]
    let shell = Shell::Cmd;
    #[cfg(unix)]
    let shell = Shell::Unix;
    let plugin = Installed::new("codex");
    plugin.goes_through_a_session("codex.json", shell);
    plugin.updates("codex.json", shell);
}

/// The other way in: what the skill tells an agent to run on Windows without a Unix shell.
#[cfg(windows)]
#[test]
fn the_skill_names_commands_that_powershell_can_run() {
    let _alone = ALONE.lock().unwrap_or_else(PoisonError::into_inner);
    let plugin = Installed::new("skill");
    let shell = Shell::PowerShell("powershell.exe");
    let script = plugin.dir.join(r"plugin\scripts\agent-lamp.ps1");
    let run = |line: &str| {
        let mut command = shell.command(line);
        plugin.environment(&mut command);
        succeed(command.stdin(Stdio::null()))
    };
    let text = run(&format!(
        "powershell -NoProfile -ExecutionPolicy Bypass -File \"{}\" skills",
        script.display()
    ));
    let open = text
        .split('`')
        .find(|part| part.ends_with(".ps1\" open"))
        .expect(&text);
    assert!(run(open).contains("http://127.0.0.1:"));
    assert!(plugin.cards().is_empty());
}
