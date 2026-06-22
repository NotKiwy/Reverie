use axum::{
    extract::{Extension, State},
    middleware,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{core::{errors::AppError, middleware::{__require_auth, AuthUser}}, AppState};

#[derive(Debug, Serialize, sqlx::FromRow)]
struct UserMe {
    pub id:         Uuid,
    pub username:   String,
    pub email:      String,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UpdateMeReq {
    pub username:   Option<String>,
    pub avatar_url: Option<String>,
}

async fn __me(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
) -> Result<Json<UserMe>, AppError> {
    let _usr = sqlx::query_as::<_, UserMe>(
        "SELECT id, username, email, avatar_url FROM users WHERE id = $1",
    )
    .bind(auth.id)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("user not found".into()))?;

    Ok(Json(_usr))
}

async fn __update_me(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<UpdateMeReq>,
) -> Result<Json<UserMe>, AppError> {
    if let Some(ref _name) = req.username {
        if _name.trim().is_empty() {
            return Err(AppError::BadRequest("username cannot be empty".into()));
        }
    }

    let _usr = sqlx::query_as::<_, UserMe>(
        "UPDATE users SET
             username   = COALESCE($1, username),
             avatar_url = COALESCE($2, avatar_url),
             updated_at = NOW()
         WHERE id = $3
         RETURNING id, username, email, avatar_url",
    )
    .bind(req.username.as_deref())
    .bind(req.avatar_url.as_deref())
    .bind(auth.id)
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(_usr))
}

pub fn __router(state: AppState) -> Router<AppState> {
    let _auth = middleware::from_fn_with_state(state, __require_auth);

    Router::new()
        .route("/me", get(__me).patch(__update_me))
        .route_layer(_auth)
}
