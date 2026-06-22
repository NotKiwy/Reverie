use axum::{extract::{Request, State}, middleware::Next, response::Response};
use axum_extra::{headers::{authorization::Bearer, Authorization}, TypedHeader};

use crate::{auth::service, core::errors::AppError, AppState};

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub id: uuid::Uuid,
}

pub async fn __require_auth(
    State(state): State<AppState>,
    TypedHeader(auth): TypedHeader<Authorization<Bearer>>,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let _claims = service::__verify_tok(auth.token(), &state.config.jwt_secret)?;
    req.extensions_mut().insert(AuthUser { id: _claims.sub });
    Ok(next.run(req).await)
}
