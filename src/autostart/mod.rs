//! Starting the one shared server when something needs it.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::foundation::settings::Settings;
use crate::foundation::{files, local_http};

const READY: Duration = Duration::from_secs(if cfg!(windows) { 8 } else { 5 });
const STEP: Duration = Duration::from_millis(50);

/// What the server inherits. The rest of a session's environment, which can
/// hold secrets, does not go into a process that outlives it.
const INHERITED: &[&str] = &[
    "HOME",
    "USERPROFILE",
    "PATH",
    "TMPDIR",
    "LANG",
    // Windows needs these for the network and for random numbers.
    "SYSTEMROOT",
    "TEMP",
    "TMP",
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
    #[cfg(windows)]
    return windows::spawn_apart(&mut command);
    #[cfg(not(windows))]
    command.spawn().map(drop)
}

#[cfg(windows)]
mod windows {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    const HANDLE_FLAG_INHERIT: u32 = 1;
    /// Handles are small multiples of four; a hook has far fewer than this.
    const LAST_HANDLE: usize = 0x4000;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetHandleInformation(handle: *mut core::ffi::c_void, mask: u32, flags: u32) -> i32;
    }

    /// Starts a process that shows no window and outlives the agent.
    pub(super) fn spawn_apart(command: &mut Command) -> std::io::Result<()> {
        // Shells pass on every handle they have. Otherwise the server would keep the
        // pipes of this hook open, and an agent that reads them to their end would
        // wait for as long as the server runs.
        for handle in (4..=LAST_HANDLE).step_by(4) {
            // SAFETY: this only changes whether children of this process get the
            // handle. For a number that is no handle it fails and changes nothing.
            unsafe { SetHandleInformation(handle as *mut _, HANDLE_FLAG_INHERIT, 0) };
        }
        let flags = CREATE_NO_WINDOW | CREATE_NEW_PROCESS_GROUP;
        // An agent may end everything in its job. Leaving the job is not always allowed.
        command
            .creation_flags(flags | CREATE_BREAKAWAY_FROM_JOB)
            .spawn()
            .or_else(|_| command.creation_flags(flags).spawn())
            .map(drop)
    }
}
