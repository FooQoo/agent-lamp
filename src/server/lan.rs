//! The home-network side: the board only, and only with the token.

use std::sync::Arc;

use axum::Router;
use axum::extract::{Query, Request, State};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use serde::Deserialize;

use super::shared::{Shared, page, static_files};

pub(super) fn router(shared: Arc<Shared>) -> Router {
    Router::new()
        .route("/", get(page))
        .route(
            "/v1/stream",
            get(|State(s): State<Arc<Shared>>| async { s.stream() }),
        )
        .route_layer(middleware::from_fn_with_state(shared.clone(), with_token))
        .merge(static_files())
        .with_state(shared)
}

#[derive(Deserialize)]
struct Key {
    #[serde(default)]
    k: String,
}

async fn with_token(
    State(shared): State<Arc<Shared>>,
    Query(key): Query<Key>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    if !same(key.k.as_bytes(), shared.token.as_bytes()) {
        return Err(StatusCode::FORBIDDEN);
    }
    Ok(next.run(request).await)
}

/// Compares without stopping at the first difference.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::same;

    #[test]
    fn only_the_whole_token_is_the_same() {
        assert!(same(b"token", b"token"));
        for other in [&b""[..], b"tok", b"tokem", b"token2"] {
            assert!(!same(other, b"token"));
        }
    }
}
