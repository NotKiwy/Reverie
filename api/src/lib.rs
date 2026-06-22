use std::sync::Arc;

use axum::{routing::get, Router};
use sqlx::PgPool;
use tower_http::trace::TraceLayer;

pub mod auth;
pub mod core;
pub mod points;
pub mod quiz;
pub mod rooms;
pub mod sync;
pub mod users;
pub mod ws;

use core::{config::Config, cors::__cors};
use ws::Hub;

#[derive(Clone)]
pub struct AppState {
    pub pool:   PgPool,
    pub config: Arc<Config>,
    pub http:   reqwest::Client,
    pub hub:    Hub,
}

pub fn app(pool: PgPool, cfg: Config) -> Router {
    let _state = AppState {
        pool,
        config: Arc::new(cfg),
        http:   reqwest::Client::new(),
        hub:    ws::__hub(),
    };

    Router::new()
        .route("/health", get(|| async { "ok" }))
        .nest("/auth",  auth::routes::__router())
        .nest("/rooms", rooms::routes::__router(_state.clone()))
        .nest("/users", users::__router(_state.clone()))
        .route("/ws/rooms/:id", get(ws::__handler))
        .with_state(_state)
        .layer(__cors())
        .layer(TraceLayer::new_for_http())
}
