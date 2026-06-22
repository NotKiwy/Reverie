use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RoomRow {
    pub id:            Uuid,
    pub name:          String,
    pub description:   Option<String>,
    pub host_id:       Uuid,
    pub host_username: String,
    pub video_url:     Option<String>,
    pub is_public:     bool,
    pub member_count:  i64,
    pub created_at:    DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct MemberRow {
    pub user_id:    Uuid,
    pub username:   String,
    pub avatar_url: Option<String>,
    pub joined_at:  DateTime<Utc>,
    pub is_host:    bool,
}

#[derive(Debug, Serialize)]
pub struct RoomDetail {
    #[serde(flatten)]
    pub room:    RoomRow,
    pub members: Vec<MemberRow>,
}

#[derive(Debug, Deserialize)]
pub struct CreateRoomReq {
    pub name:        String,
    pub description: Option<String>,
    pub video_url:   Option<String>,
    #[serde(default = "default_public")]
    pub is_public:   bool,
}

fn default_public() -> bool { true }

#[derive(Debug, Deserialize)]
pub struct UpdateRoomReq {
    pub name:        Option<String>,
    pub description: Option<String>,
    pub video_url:   Option<String>,
    pub is_public:   Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ListQuery {
    pub limit:  Option<i64>,
    pub offset: Option<i64>,
}
