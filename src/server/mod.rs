//! The board server. The localhost side receives events and shows the board;
//! the optional home-network side only shows it, and only to holders of the token.

mod lan;
mod local;
mod pairing;
mod shared;

use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use tokio::net::TcpListener;

use crate::domain::Board;
use crate::foundation::clock::now_ms;
use crate::foundation::settings::{Settings, VERSION};
use shared::Shared;

/// How long a card without news stays.
const CARD_TTL_MS: u64 = 6 * 3_600_000;
/// How long the server stays without cards and without an open page.
const IDLE: Duration = Duration::from_secs(30 * 60);
/// Cards are taken over only from a server that has just left.
const HANDOFF_MS: u64 = 60_000;

/// Runs until the server is stopped, replaced, or idle.
pub fn serve(settings: Settings) -> std::io::Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(run(settings))
}

async fn run(settings: Settings) -> std::io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, settings.port)).await?;
    let token = pairing::load_or_create_token(&settings.data_dir)?;
    let shared = Shared::new(settings.clone(), token, take_over(&settings));
    if settings.lan {
        // A busy network port must not take the local board down.
        match TcpListener::bind((Ipv4Addr::UNSPECIFIED, settings.lan_port())).await {
            Ok(lan_listener) => {
                let router = lan::router(shared.clone());
                tokio::spawn(async move { axum::serve(lan_listener, router).await });
            }
            Err(e) => eprintln!("cannot show the board on the network: {e}"),
        }
    }
    eprintln!(
        "agent-lamp {VERSION} on 127.0.0.1:{}, network board: {}",
        settings.port, settings.lan
    );

    let idle = std::env::var("AGENT_LAMP_IDLE_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .map_or(IDLE, Duration::from_secs);
    tokio::select! {
        result = axum::serve(listener, local::router(shared.clone())) => result?,
        () = housekeeping(&shared, idle) => eprintln!("stopped: not in use"),
        () = leave(&shared, &settings) => eprintln!("stopped: asked to"),
    }
    Ok(())
}

/// Ends when asked to. The cards are saved while the port is still held, because
/// the next server reads them as soon as the port is free.
async fn leave(shared: &Shared, settings: &Settings) {
    let handoff = shared.stopped().await;
    // Let the reply that announced the stop go out.
    tokio::time::sleep(Duration::from_millis(50)).await;
    if handoff {
        shared.save(&handoff_path(settings));
    }
}

async fn housekeeping(shared: &Shared, idle: Duration) {
    let mut tick = tokio::time::interval((idle / 4).min(Duration::from_secs(60)));
    let mut last_used = Instant::now();
    loop {
        tick.tick().await;
        shared.prune(CARD_TTL_MS);
        if shared.in_use() {
            last_used = Instant::now();
        } else if last_used.elapsed() >= idle {
            return;
        }
    }
}

fn handoff_path(settings: &Settings) -> std::path::PathBuf {
    settings.data_dir.join("handoff.json")
}

/// The cards of the server this one replaces.
fn take_over(settings: &Settings) -> Board {
    let path = handoff_path(settings);
    let saved = std::fs::read(&path).ok();
    let _ = std::fs::remove_file(&path);
    saved
        .and_then(|bytes| serde_json::from_slice::<(u64, Board)>(&bytes).ok())
        .filter(|(at, _)| now_ms().saturating_sub(*at) <= HANDOFF_MS)
        .map(|(_, board)| board)
        .unwrap_or_default()
}
