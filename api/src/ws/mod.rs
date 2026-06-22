use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Instant,
};

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::StatusCode,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::{auth::service::__verify_tok, AppState};

#[derive(Deserialize, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ClientMsg {
    Play  { pos: f64 },
    Pause { pos: f64 },
    Seek  { pos: f64 },
}

#[derive(Serialize, Clone, Debug)]
struct SyncPayload {
    #[serde(rename = "type")]
    kind:     &'static str,
    playing:  bool,
    position: f64,
    host_id:  String,
}

pub(crate) struct RoomPlayback {
    playing:    bool,
    position:   f64,
    updated_at: Instant,
    host_id:    Uuid,
    tx:         broadcast::Sender<String>,
}

impl RoomPlayback {
    fn live_pos(&self) -> f64 {
        if self.playing {
            self.position + self.updated_at.elapsed().as_secs_f64()
        } else {
            self.position
        }
    }

    fn sync_json(&self) -> String {
        serde_json::to_string(&SyncPayload {
            kind:     "sync",
            playing:  self.playing,
            position: self.live_pos(),
            host_id:  self.host_id.to_string(),
        })
        .unwrap()
    }
}

pub type Hub = Arc<Mutex<HashMap<Uuid, RoomPlayback>>>;

pub fn __hub() -> Hub {
    Arc::new(Mutex::new(HashMap::new()))
}

#[derive(Deserialize)]
pub struct WsQuery {
    token: String,
}

pub async fn __handler(
    ws: WebSocketUpgrade,
    Path(room_id): Path<Uuid>,
    Query(q): Query<WsQuery>,
    State(st): State<AppState>,
) -> impl IntoResponse {
    let _claims = match __verify_tok(&q.token, &st.config.jwt_secret) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, "invalid token").into_response(),
    };
    let _uid = _claims.sub;

    let _room = match crate::rooms::service::__get(&st.pool, room_id).await {
        Ok(Some(r)) => r,
        _ => return (StatusCode::NOT_FOUND, "room not found").into_response(),
    };

    ws.on_upgrade(move |socket| __handle(socket, room_id, _uid, _room.host_id, st.hub))
        .into_response()
}

async fn __handle(socket: WebSocket, room_id: Uuid, uid: Uuid, host_id: Uuid, hub: Hub) {
    let (mut _sink, mut _stream) = socket.split();
    let _is_host = uid == host_id;

    let (_tx, _initial) = {
        let mut _map = hub.lock().unwrap();
        let _pb = _map.entry(room_id).or_insert_with(|| {
            let (_tx, _) = broadcast::channel(64);
            RoomPlayback {
                playing:    false,
                position:   0.0,
                updated_at: Instant::now(),
                host_id,
                tx:         _tx,
            }
        });
        (_pb.tx.clone(), _pb.sync_json())
    };

    let _ = _sink.send(Message::Text(_initial.into())).await;

    let mut _rx = _tx.subscribe();

    loop {
        tokio::select! {
            _msg = _stream.next() => {
                let Some(Ok(_msg)) = _msg else { break };
                let Message::Text(_text) = _msg else { continue };

                if !_is_host { continue; }

                let Ok(_cmd) = serde_json::from_str::<ClientMsg>(&_text) else { continue };

                let _json = {
                    let mut _map = hub.lock().unwrap();
                    let Some(_pb) = _map.get_mut(&room_id) else { break };
                    match _cmd {
                        ClientMsg::Play  { pos } => {
                            _pb.playing    = true;
                            _pb.position   = pos;
                            _pb.updated_at = Instant::now();
                        }
                        ClientMsg::Pause { pos } => {
                            _pb.playing    = false;
                            _pb.position   = pos;
                            _pb.updated_at = Instant::now();
                        }
                        ClientMsg::Seek  { pos } => {
                            _pb.position   = pos;
                            _pb.updated_at = Instant::now();
                        }
                    }
                    _pb.sync_json()
                };

                let _ = _tx.send(_json);
            }

            _bcast = _rx.recv() => {
                match _bcast {
                    Ok(_json) => { let _ = _sink.send(Message::Text(_json.into())).await; }
                    Err(_)    => break,
                }
            }
        }
    }
}
