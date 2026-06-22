use sqlx::PgPool;
use uuid::Uuid;

use super::model::{MemberRow, RoomRow};

const ROOM_SELECT: &str = r#"
    SELECT r.id, r.name, r.description, r.host_id, u.username AS host_username,
           r.video_url, r.is_public, r.created_at,
           COUNT(rm.user_id)::BIGINT AS member_count
    FROM rooms r
    JOIN users u ON u.id = r.host_id
    LEFT JOIN room_members rm ON rm.room_id = r.id
"#;

pub async fn __list(pool: &PgPool, limit: i64, offset: i64) -> sqlx::Result<Vec<RoomRow>> {
    let _sql = format!(
        "{ROOM_SELECT} WHERE r.is_public = true GROUP BY r.id, u.username \
         ORDER BY r.created_at DESC LIMIT $1 OFFSET $2"
    );
    sqlx::query_as::<_, RoomRow>(&_sql)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await
}

pub async fn __get(pool: &PgPool, id: Uuid) -> sqlx::Result<Option<RoomRow>> {
    let _sql = format!(
        "{ROOM_SELECT} WHERE r.id = $1 GROUP BY r.id, u.username"
    );
    sqlx::query_as::<_, RoomRow>(&_sql)
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn __members(pool: &PgPool, room_id: Uuid) -> sqlx::Result<Vec<MemberRow>> {
    sqlx::query_as::<_, MemberRow>(
        r#"SELECT rm.user_id, u.username, u.avatar_url, rm.joined_at,
                  (r.host_id = rm.user_id) AS is_host
           FROM room_members rm
           JOIN users u ON u.id = rm.user_id
           JOIN rooms r ON r.id = rm.room_id
           WHERE rm.room_id = $1
           ORDER BY is_host DESC, rm.joined_at ASC"#,
    )
    .bind(room_id)
    .fetch_all(pool)
    .await
}

pub async fn __create(
    pool: &PgPool,
    host_id: Uuid,
    name: &str,
    description: Option<&str>,
    video_url: Option<&str>,
    is_public: bool,
) -> sqlx::Result<Uuid> {
    let mut _tx = pool.begin().await?;

    let _id = sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO rooms (name, description, host_id, video_url, is_public)
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(name)
    .bind(description)
    .bind(host_id)
    .bind(video_url)
    .bind(is_public)
    .fetch_one(&mut *_tx)
    .await?;

    sqlx::query("INSERT INTO room_members (room_id, user_id) VALUES ($1, $2)")
        .bind(_id)
        .bind(host_id)
        .execute(&mut *_tx)
        .await?;

    _tx.commit().await?;
    Ok(_id)
}

pub async fn __update(
    pool: &PgPool,
    id: Uuid,
    host_id: Uuid,
    name: Option<&str>,
    description: Option<&str>,
    video_url: Option<&str>,
    is_public: Option<bool>,
) -> sqlx::Result<Option<Uuid>> {
    sqlx::query_scalar::<_, Uuid>(
        "UPDATE rooms SET
             name        = COALESCE($1, name),
             description = COALESCE($2, description),
             video_url   = COALESCE($3, video_url),
             is_public   = COALESCE($4, is_public),
             updated_at  = NOW()
         WHERE id = $5 AND host_id = $6
         RETURNING id",
    )
    .bind(name)
    .bind(description)
    .bind(video_url)
    .bind(is_public)
    .bind(id)
    .bind(host_id)
    .fetch_optional(pool)
    .await
}

pub async fn __delete(pool: &PgPool, id: Uuid, host_id: Uuid) -> sqlx::Result<bool> {
    let _res = sqlx::query("DELETE FROM rooms WHERE id = $1 AND host_id = $2")
        .bind(id)
        .bind(host_id)
        .execute(pool)
        .await?;
    Ok(_res.rows_affected() > 0)
}

pub async fn __join(pool: &PgPool, room_id: Uuid, user_id: Uuid) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO room_members (room_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(room_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn __leave(pool: &PgPool, room_id: Uuid, user_id: Uuid) -> sqlx::Result<bool> {
    let _res = sqlx::query(
        "DELETE FROM room_members WHERE room_id = $1 AND user_id = $2",
    )
    .bind(room_id)
    .bind(user_id)
    .execute(pool)
    .await?;
    Ok(_res.rows_affected() > 0)
}
