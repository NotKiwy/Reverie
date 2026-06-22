use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{core::{errors::AppError, middleware::AuthUser}, AppState};
use super::{model::*, service};

pub async fn __list(
    State(state): State<AppState>,
    Query(q): Query<ListQuery>,
) -> Result<Json<Vec<RoomRow>>, AppError> {
    let _rooms = service::__list(&state.pool, q.limit.unwrap_or(30), q.offset.unwrap_or(0)).await?;
    Ok(Json(_rooms))
}

pub async fn __get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<RoomDetail>, AppError> {
    let _room = service::__get(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("room not found".into()))?;

    let _members = service::__members(&state.pool, id).await?;
    Ok(Json(RoomDetail { room: _room, members: _members }))
}

pub async fn __create(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Json(req): Json<CreateRoomReq>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    if req.name.trim().is_empty() {
        return Err(AppError::BadRequest("name cannot be empty".into()));
    }

    let _id = service::__create(
        &state.pool,
        auth.id,
        req.name.trim(),
        req.description.as_deref(),
        req.video_url.as_deref(),
        req.is_public,
    )
    .await?;

    let _room = service::__get(&state.pool, _id)
        .await?
        .ok_or_else(|| AppError::Internal("room vanished after insert".into()))?;

    let _members = service::__members(&state.pool, _id).await?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::to_value(RoomDetail { room: _room, members: _members }).unwrap()),
    ))
}

pub async fn __update(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
    Json(req): Json<UpdateRoomReq>,
) -> Result<Json<RoomRow>, AppError> {
    let _updated = service::__update(
        &state.pool,
        id,
        auth.id,
        req.name.as_deref(),
        req.description.as_deref(),
        req.video_url.as_deref(),
        req.is_public,
    )
    .await?;

    if _updated.is_none() {
        return Err(AppError::NotFound("room not found or you are not the host".into()));
    }

    let _room = service::__get(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::Internal("room not found after update".into()))?;

    Ok(Json(_room))
}

pub async fn __delete(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let _deleted = service::__delete(&state.pool, id, auth.id).await?;
    if !_deleted {
        return Err(AppError::NotFound("room not found or you are not the host".into()));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn __join(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let _room = service::__get(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("room not found".into()))?;

    if !_room.is_public && _room.host_id != auth.id {
        return Err(AppError::Unauthorized("room is private".into()));
    }

    service::__join(&state.pool, id, auth.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn __leave(
    State(state): State<AppState>,
    Extension(auth): Extension<AuthUser>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let _room = service::__get(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("room not found".into()))?;

    if _room.host_id == auth.id {
        return Err(AppError::BadRequest(
            "host cannot leave — delete the room or transfer ownership".into(),
        ));
    }

    service::__leave(&state.pool, id, auth.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn __members(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<MemberRow>>, AppError> {
    service::__get(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("room not found".into()))?;

    let _members = service::__members(&state.pool, id).await?;
    Ok(Json(_members))
}
