//! Starting the one shared server when something needs it.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::foundation::settings::Settings;
use crate::foundation::{files, local_http};

const READY: Duration = Duration::from_secs(5);
const STEP: Duration = Duration::from_millis(50);

/// What the server inherits. The rest of a session's environment, which can
/// hold secrets, does not go into a process that outlives it.
const INHERITED: &[&str] = &[
    "HOME",
    "USERPROFILE",
    "PATH",
    "TMPDIR",
    "LANG",
    "AGENT_LAMP_IDLE_SECS",
];

fn paused_marker(settings: &Settings) -> PathBuf {
    settings.data_dir.join("paused")
}

/// Keep hooks from starting the server again. Left by `agent-lamp stop`.
pub fn pause(settings: &Settings) -> std::io::Result<()> {
    files::write(&paused_marker(settings), b"")
}

pub fn resume(settings: &Settings) {
    let _ = std::fs::remove_file(paused_marker(settings));
}

/// Start the server for a hook unless the user stopped it. `replacing` waits
/// for the current one to leave the port first. True when one is ready.
pub fn from_hook(settings: &Settings, replacing: bool) -> bool {
    !paused_marker(settings).exists() && ensure(settings, replacing)
}

/// Start the server if none runs, and wait until it accepts connections.
pub fn ensure(settings: &Settings, replacing: bool) -> bool {
    let deadline = Instant::now() + READY;
    let accepts = || local_http::accepts(settings.port);
    if replacing {
        wait_until(deadline, || !accepts());
    }
    // One process starts it; the others wait for that one.
    let mut lock: Option<File> = None;
    wait_until(deadline, || {
        if accepts() {
            return true;
        }
        if lock.is_none() {
            lock = files::try_lock(&settings.data_dir.join("start.lock"));
            // It may have become ready just before we got the lock.
            if lock.is_some() && !accepts() {
                let _ = spawn(settings);
            }
        }
        false
    })
}

fn wait_until(deadline: Instant, mut done: impl FnMut() -> bool) -> bool {
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(STEP);
    }
}

fn spawn(settings: &Settings) -> std::io::Result<()> {
    let log = files::append(&settings.data_dir.join("server.log"))?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("serve")
        .env_clear()
        .envs(
            INHERITED
                .iter()
                .filter_map(|k| Some((k, std::env::var_os(k)?))),
        )
        .env("AGENT_LAMP_HOME", &settings.data_dir)
        .env("AGENT_LAMP_PORT", settings.port.to_string())
        .env("AGENT_LAMP_LAN", if settings.lan { "1" } else { "0" })
        .current_dir(&settings.data_dir)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        // SAFETY: setsid is async-signal-safe and touches no memory of ours.
        // A session of its own keeps the server alive when the agent ends.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
    }
    command.spawn().map(drop)
}
