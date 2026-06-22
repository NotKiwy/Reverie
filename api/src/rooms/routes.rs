use axum::{
    middleware,
    routing::{get, patch, post},
    Router,
};

use crate::{core::middleware::__require_auth, AppState};
use super::handler;

pub fn __router(state: AppState) -> Router<AppState> {
    let _auth = middleware::from_fn_with_state(state, __require_auth);

    let _public = Router::new()
        .route("/",           get(handler::__list))
        .route("/:id",        get(handler::__get))
        .route("/:id/members", get(handler::__members));

    let _protected = Router::new()
        .route("/",           post(handler::__create))
        .route("/:id",        patch(handler::__update).delete(handler::__delete))
        .route("/:id/join",   post(handler::__join))
        .route("/:id/leave",  post(handler::__leave))
        .route_layer(_auth);

    Router::new()
        .merge(_public)
        .merge(_protected)
}
