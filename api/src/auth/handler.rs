use axum::{
    extract::{Query, State},
    response::Redirect,
    Json,
};

use crate::{core::errors::AppError, AppState};
use super::{
    model::{AuthResponse, LoginRequest, OAuthCallback, RefreshRequest, RegisterRequest, UserPublic},
    service,
};

pub async fn __register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let _exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)",
    )
    .bind(&req.email)
    .fetch_one(&state.pool)
    .await?;

    if _exists {
        return Err(AppError::Conflict("email already registered".into()));
    }

    let _hash = service::__hash_pwd(&req.password)?;

    let _usr = sqlx::query_as::<_, UserPublic>(
        "INSERT INTO users (username, email, password_hash)
         VALUES ($1, $2, $3)
         RETURNING id, username, email, avatar_url",
    )
    .bind(&req.username)
    .bind(&req.email)
    .bind(&_hash)
    .fetch_one(&state.pool)
    .await?;

    let _tok = service::__sign_tok(_usr.id, &state.config.jwt_secret)?;
    let _refresh = service::__sign_refresh(_usr.id, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse { access_token: _tok, refresh_token: _refresh, user: _usr }))
}

pub async fn __login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let _row = sqlx::query_as::<_, (uuid::Uuid, String, String, Option<String>, Option<String>)>(
        "SELECT id, username, email, password_hash, avatar_url FROM users WHERE email = $1",
    )
    .bind(&req.email)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("invalid credentials".into()))?;

    let _hash = _row.3
        .ok_or_else(|| AppError::BadRequest("use OAuth to sign in".into()))?;

    if !service::__verify_pwd(&req.password, &_hash)? {
        return Err(AppError::Unauthorized("invalid credentials".into()));
    }

    let _usr = UserPublic { id: _row.0, username: _row.1, email: _row.2, avatar_url: _row.4 };
    let _tok = service::__sign_tok(_usr.id, &state.config.jwt_secret)?;
    let _refresh = service::__sign_refresh(_usr.id, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse { access_token: _tok, refresh_token: _refresh, user: _usr }))
}

pub async fn __refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let _claims = service::__verify_tok(&req.refresh_token, &state.config.jwt_secret)?;

    let _usr = sqlx::query_as::<_, UserPublic>(
        "SELECT id, username, email, avatar_url FROM users WHERE id = $1",
    )
    .bind(_claims.sub)
    .fetch_optional(&state.pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("usr not found".into()))?;

    let _tok = service::__sign_tok(_usr.id, &state.config.jwt_secret)?;
    let _refresh = service::__sign_refresh(_usr.id, &state.config.jwt_secret)?;

    Ok(Json(AuthResponse { access_token: _tok, refresh_token: _refresh, user: _usr }))
}

pub async fn __google_redirect(State(state): State<AppState>) -> Redirect {
    let _state = service::__gen_state();
    let _url = service::__google_url(
        &state.config.google_client_id,
        &state.config.google_redirect_uri,
        &_state,
    );
    Redirect::to(&_url)
}

pub async fn __google_cb(
    State(state): State<AppState>,
    Query(params): Query<OAuthCallback>,
) -> Result<Redirect, AppError> {
    let _g_usr = service::__fetch_google_usr(&state.http, &state.config, &params.code).await?;
    let _email = _g_usr.email.clone();

    let _usr = __find_or_mk_usr(
        &state, "google", &_g_usr.id, &_email, &_g_usr.name, _g_usr.picture.as_deref(),
    ).await?;

    let _tok = service::__sign_tok(_usr.id, &state.config.jwt_secret)?;
    let _refresh = service::__sign_refresh(_usr.id, &state.config.jwt_secret)?;

    Ok(Redirect::to(&format!(
        "{}/auth/callback?access_token={}&refresh_token={}",
        state.config.frontend_url, _tok, _refresh
    )))
}

pub async fn __github_redirect(State(state): State<AppState>) -> Redirect {
    let _state = service::__gen_state();
    let _url = service::__github_url(
        &state.config.github_client_id,
        &state.config.github_redirect_uri,
        &_state,
    );
    Redirect::to(&_url)
}

pub async fn __github_cb(
    State(state): State<AppState>,
    Query(params): Query<OAuthCallback>,
) -> Result<Redirect, AppError> {
    let _gh_usr = service::__fetch_github_usr(&state.http, &state.config, &params.code).await?;
    let _email = _gh_usr.email
        .ok_or_else(|| AppError::BadRequest("GitHub account has no verified email".into()))?;

    let _usr = __find_or_mk_usr(
        &state, "github", &_gh_usr.id.to_string(), &_email, &_gh_usr.login, _gh_usr.avatar_url.as_deref(),
    ).await?;

    let _tok = service::__sign_tok(_usr.id, &state.config.jwt_secret)?;
    let _refresh = service::__sign_refresh(_usr.id, &state.config.jwt_secret)?;

    Ok(Redirect::to(&format!(
        "{}/auth/callback?access_token={}&refresh_token={}",
        state.config.frontend_url, _tok, _refresh
    )))
}

async fn __find_or_mk_usr(
    state: &AppState,
    provider: &str,
    provider_uid: &str,
    email: &str,
    username: &str,
    avatar: Option<&str>,
) -> Result<UserPublic, AppError> {
    let _existing = sqlx::query_as::<_, UserPublic>(
        "SELECT u.id, u.username, u.email, u.avatar_url
         FROM users u
         JOIN oauth_accounts oa ON oa.user_id = u.id
         WHERE oa.provider = $1 AND oa.provider_user_id = $2",
    )
    .bind(provider)
    .bind(provider_uid)
    .fetch_optional(&state.pool)
    .await?;

    if let Some(usr) = _existing {
        return Ok(usr);
    }

    let _by_email = sqlx::query_scalar::<_, uuid::Uuid>(
        "SELECT id FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(&state.pool)
    .await?;

    let _uid = if let Some(id) = _by_email {
        id
    } else {
        sqlx::query_scalar::<_, uuid::Uuid>(
            "INSERT INTO users (username, email, avatar_url) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(username)
        .bind(email)
        .bind(avatar)
        .fetch_one(&state.pool)
        .await?
    };

    sqlx::query(
        "INSERT INTO oauth_accounts (user_id, provider, provider_user_id)
         VALUES ($1, $2, $3)
         ON CONFLICT (provider, provider_user_id) DO NOTHING",
    )
    .bind(_uid)
    .bind(provider)
    .bind(provider_uid)
    .execute(&state.pool)
    .await?;

    sqlx::query_as::<_, UserPublic>(
        "SELECT id, username, email, avatar_url FROM users WHERE id = $1",
    )
    .bind(_uid)
    .fetch_one(&state.pool)
    .await
    .map_err(Into::into)
}
