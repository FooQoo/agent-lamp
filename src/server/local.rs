//! The localhost side: receives events, shows the board and the pairing code.

use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use super::pairing;
use super::shared::{Shared, file, page, static_files};
use crate::domain::Event;
use crate::foundation::settings::{VERSION, is_newer};

const WORKER: &str = include_str!("../../web/sw.js");
const MANIFEST: &str = include_str!("../../web/manifest.webmanifest");
const MAX_BODY: usize = 16 * 1024;

pub(super) fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/", get(page))
        .merge(static_files())
        .route(
            "/sw.js",
            get(|| async { file("text/javascript; charset=utf-8", WORKER) }),
        )
        .route(
            "/manifest.webmanifest",
            get(|| async { file("application/manifest+json", MANIFEST) }),
        )
        .route("/pair", get(pair))
        .route(
            "/v1/stream",
            get(|State(s): State<Arc<Shared>>| async { s.stream() }),
        )
        .route("/v1/sessions", get(sessions))
        .route("/v1/events", post(events))
        .route("/v1/shutdown", post(shutdown))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn_with_state(
            shared.clone(),
            only_this_machine,
        ))
        .with_state(shared)
}

/// A web page elsewhere can point its own name at 127.0.0.1 (DNS rebinding);
/// such a request still carries that name. JSON bodies, which every POST
/// requires, cannot be sent across sites without a permission we never give.
async fn only_this_machine(
    State(shared): State<Arc<Shared>>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let port = shared.settings.port;
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok());
    match host {
        Some(h) if h == format!("127.0.0.1:{port}") || h == format!("localhost:{port}") => {
            Ok(next.run(request).await)
        }
        _ => Err(StatusCode::MISDIRECTED_REQUEST),
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    Many(Vec<Event>),
    One(Box<Event>),
}

async fn events(
    State(shared): State<Arc<Shared>>,
    headers: HeaderMap,
    Json(body): Json<OneOrMany>,
) -> StatusCode {
    let sent = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    // Older sessions keep running their older plugin, so only a newer version
    // replaces this server; otherwise two sessions would replace it in turn.
    let newer = sent("x-agent-lamp-version").is_some_and(|v| is_newer(v, VERSION));
    let lan_changed = sent("x-agent-lamp-lan").is_some_and(|v| (v == "1") != shared.settings.lan);
    if newer || lan_changed {
        shared.request_stop(true);
        return StatusCode::CONFLICT;
    }
    let events = match body {
        OneOrMany::Many(events) => events,
        OneOrMany::One(event) => vec![*event],
    };
    match shared.apply(&events) {
        true => StatusCode::NO_CONTENT,
        false => StatusCode::BAD_REQUEST,
    }
}

async fn shutdown(
    State(shared): State<Arc<Shared>>,
    Json(_): Json<serde_json::Value>,
) -> StatusCode {
    shared.request_stop(false);
    StatusCode::NO_CONTENT
}

async fn sessions(State(shared): State<Arc<Shared>>) -> Response {
    file("application/json", shared.snapshot())
}

async fn pair(State(shared): State<Arc<Shared>>, headers: HeaderMap) -> Response {
    let accept = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok());
    file(
        "text/html; charset=utf-8",
        pairing::page(&shared.settings, &shared.token, accept.unwrap_or_default()),
    )
}
