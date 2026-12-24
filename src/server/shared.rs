//! The state both sides of the server share.

use std::convert::Infallible;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::Router;
use axum::http::header;
use axum::response::sse::{self, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use serde::Serialize;
use tokio::sync::watch;
use tokio_stream::StreamExt;
use tokio_stream::wrappers::WatchStream;

use crate::domain::{Board, Event, Snapshot};
use crate::foundation::clock::now_ms;
use crate::foundation::files;
use crate::foundation::settings::{Settings, VERSION};

const PAGE: &str = include_str!("../../web/index.html");
const SCRIPT: &str = include_str!("../../web/board.js");
const ICON_64: &[u8] = include_bytes!("../../web/icon-64.png");
const ICON_180: &[u8] = include_bytes!("../../web/icon-180.png");
const ICON_512: &[u8] = include_bytes!("../../web/icon-512.png");

pub(super) struct Shared {
    pub settings: Settings,
    pub token: String,
    board: Mutex<Board>,
    updates: watch::Sender<String>,
    open_pages: AtomicUsize,
    /// Set once the server should end; the value says whether another takes over.
    stop: watch::Sender<Option<bool>>,
}

impl Shared {
    pub fn new(settings: Settings, token: String, board: Board) -> Arc<Self> {
        let (updates, _) = watch::channel(render(&board));
        Arc::new(Shared {
            settings,
            token,
            board: Mutex::new(board),
            updates,
            open_pages: AtomicUsize::new(0),
            stop: watch::channel(None).0,
        })
    }

    fn board(&self) -> MutexGuard<'_, Board> {
        self.board.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether every event was usable.
    pub fn apply(&self, events: &[Event]) -> bool {
        let mut board = self.board();
        let usable = events.iter().filter(|e| board.apply(e, now_ms())).count();
        if usable > 0 {
            self.updates.send_replace(render(&board));
        }
        usable == events.len()
    }

    pub fn prune(&self) {
        let mut board = self.board();
        if board.prune(now_ms()) {
            self.updates.send_replace(render(&board));
        }
    }

    pub fn in_use(&self) -> bool {
        !self.board().is_empty() || self.open_pages.load(Ordering::Relaxed) > 0
    }

    pub fn snapshot(&self) -> String {
        render(&self.board())
    }

    pub fn save(&self, path: &Path) {
        if let Ok(json) = serde_json::to_vec(&(now_ms(), &*self.board())) {
            let _ = files::write(path, &json);
        }
    }

    pub fn request_stop(&self, handoff: bool) {
        self.stop.send_replace(Some(handoff));
    }

    /// Waits for a request to stop. True when another server takes over.
    pub async fn stopped(&self) -> bool {
        let mut stop = self.stop.subscribe();
        match stop.wait_for(Option::is_some).await {
            Ok(value) => value.unwrap_or_default(),
            Err(_) => false,
        }
    }

    /// The live feed of a board page.
    pub fn stream(self: Arc<Self>) -> Response {
        let page = OpenPage::new(self.clone());
        let first = self.snapshot();
        // Only the changes after `first`, which carries the current time.
        let changes = WatchStream::from_changes(self.updates.subscribe());
        let events = tokio_stream::once(first).chain(changes).map(move |data| {
            let _open = &page;
            let retry = Duration::from_secs(2);
            Ok::<_, Infallible>(sse::Event::default().retry(retry).data(data))
        });
        let alive = KeepAlive::new().interval(Duration::from_secs(15));
        (
            [(header::CACHE_CONTROL, "no-store")],
            Sse::new(events).keep_alive(alive),
        )
            .into_response()
    }
}

/// What a page receives. It reloads itself when the version changes.
#[derive(Serialize)]
struct Update<'a> {
    version: &'static str,
    #[serde(flatten)]
    board: Snapshot<'a>,
}

fn render(board: &Board) -> String {
    let update = Update {
        version: VERSION,
        board: board.snapshot(now_ms()),
    };
    serde_json::to_string(&update).unwrap_or_default()
}

/// Counts an open board page for as long as its stream lives.
struct OpenPage(Arc<Shared>);

impl OpenPage {
    fn new(shared: Arc<Shared>) -> Self {
        shared.open_pages.fetch_add(1, Ordering::Relaxed);
        OpenPage(shared)
    }
}

impl Drop for OpenPage {
    fn drop(&mut self) {
        self.0.open_pages.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(super) fn file(kind: &'static str, body: impl IntoResponse) -> Response {
    (
        [
            (header::CONTENT_TYPE, kind),
            (header::CACHE_CONTROL, "no-store"),
        ],
        body,
    )
        .into_response()
}

pub(super) async fn page() -> Response {
    file("text/html; charset=utf-8", PAGE)
}

/// The files that are the same for everyone and hold no data.
pub(super) fn static_files<S: Clone + Send + Sync + 'static>() -> Router<S> {
    let icon = |bytes: &'static [u8]| get(move || async move { file("image/png", bytes) });
    Router::new()
        .route("/board.js", get(script))
        .route("/icon-64.png", icon(ICON_64))
        .route("/icon-180.png", icon(ICON_180))
        .route("/icon-512.png", icon(ICON_512))
}

async fn script() -> Response {
    file("text/javascript; charset=utf-8", SCRIPT)
}
