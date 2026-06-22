use axum::{
    routing::{get, post},
    Router,
};

use crate::AppState;
use super::handler;

pub fn __router() -> Router<AppState> {
    Router::new()
        .route("/register", post(handler::__register))
        .route("/login", post(handler::__login))
        .route("/refresh", post(handler::__refresh))
        .route("/oauth/google", get(handler::__google_redirect))
        .route("/oauth/google/callback", get(handler::__google_cb))
        .route("/oauth/github", get(handler::__github_redirect))
        .route("/oauth/github/callback", get(handler::__github_cb))
}
