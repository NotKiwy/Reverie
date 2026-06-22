CREATE TABLE rooms (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT NOT NULL,
    description TEXT,
    host_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    video_url   TEXT,
    is_public   BOOLEAN NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE room_members (
    room_id   UUID NOT NULL REFERENCES rooms(id) ON DELETE CASCADE,
    user_id   UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);

CREATE INDEX idx_rooms_host_id    ON rooms(host_id);
CREATE INDEX idx_rooms_is_public  ON rooms(is_public, created_at DESC);
CREATE INDEX idx_rm_room_id       ON room_members(room_id);
CREATE INDEX idx_rm_user_id       ON room_members(user_id);
