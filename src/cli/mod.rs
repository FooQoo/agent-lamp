//! The command line.

mod demo;

use std::process::{Command, ExitCode, Stdio};

use crate::foundation::local_http::{self, Reply};
use crate::foundation::settings::{Settings, VERSION};
use crate::{agent, autostart, server, skills};

const USAGE: &str = "usage: agent-lamp <command>

  open [--pair]        start the board if needed and open it (--pair: the QR code)
  stop                 stop the board until the next `open`
  demo [--clear]       show sample cards, or remove them
  skills               print the instructions for a coding agent
  serve                run the server in the foreground
  hook --agent <name>  report a hook event of claude or codex from standard input";

pub fn run() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["hook", "--agent", name] => {
            // Whatever happens, the agent must not notice.
            std::panic::set_hook(Box::new(|_| {}));
            let _ = std::panic::catch_unwind(|| agent::run(name));
            ExitCode::SUCCESS
        }
        ["serve"] => match server::serve(Settings::load()) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => fail(&format!("cannot run the board: {e}")),
        },
        ["open"] => open(""),
        ["open", "--pair"] => open("pair"),
        ["stop"] => stop(),
        ["demo"] => demo::run(&Settings::load(), false),
        ["demo", "--clear"] => demo::run(&Settings::load(), true),
        ["skills"] => {
            let launcher = std::env::var("AGENT_LAMP_LAUNCHER").ok();
            print!("{}", skills::render(launcher.as_deref()));
            ExitCode::SUCCESS
        }
        ["--version"] => {
            println!("agent-lamp {VERSION}");
            ExitCode::SUCCESS
        }
        _ => fail(USAGE),
    }
}

fn fail(message: &str) -> ExitCode {
    eprintln!("{message}");
    ExitCode::FAILURE
}

fn start(settings: &Settings) -> bool {
    autostart::resume(settings);
    autostart::ensure(settings, false)
}

fn open(path: &str) -> ExitCode {
    let settings = Settings::load();
    if !start(&settings) {
        let log = settings.data_dir.join("server.log");
        return fail(&format!("the board did not start; see {}", log.display()));
    }
    let url = format!("http://127.0.0.1:{}/{path}", settings.port);
    println!("{url}");
    // The address is printed, so a machine without a browser still works.
    if std::env::var_os("AGENT_LAMP_NO_BROWSER").is_none() {
        browse(&url);
    }
    ExitCode::SUCCESS
}

fn browse(url: &str) {
    let (program, before): (_, &[&str]) = if cfg!(target_os = "macos") {
        ("open", &[])
    } else if cfg!(windows) {
        ("rundll32", &["url.dll,FileProtocolHandler"])
    } else {
        ("xdg-open", &[])
    };
    // Not waited for: some openers stay for as long as the browser does.
    let _ = Command::new(program)
        .args(before)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

fn stop() -> ExitCode {
    let settings = Settings::load();
    if let Err(e) = autostart::pause(&settings) {
        return fail(&format!("cannot keep the board stopped: {e}"));
    }
    match local_http::post(settings.port, "/v1/shutdown", &[], "{}") {
        Reply::Status(204) => println!("stopped until the board is opened again"),
        Reply::NotRunning => println!("not running; it stays stopped until the board is opened"),
        _ => return fail("the board did not answer"),
    }
    ExitCode::SUCCESS
}
