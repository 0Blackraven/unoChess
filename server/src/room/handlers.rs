use axum::{
    Json,
    extract::{Path, State},
};

use super::{
    manager::SharedRoomManager,
    models::*,
};

pub async fn create_room(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<CreateRoomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;

    let room = match body.room_type {
        RoomType::Private => mgr.create_room(RoomType::Private, body.player_id),
        RoomType::Random  => mgr.join_random(&body.player_id),
        RoomType::Ai      => mgr.create_ai_room(body.player_id),
    };

    Json(RoomResponse::ok("Waiting for opponent to join", room))
}

pub async fn join_room(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<JoinRoomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;

    match mgr.join_by_id(&body.room_id, &body.player_id) {
        Ok(room) => Json(RoomResponse::ok("Joined room – connect via the ws_url", room)),
        Err(err) => Json(RoomResponse::error(err)),
    }
}

pub async fn join_random(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<JoinRandomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;
    let room = mgr.join_random(&body.player_id);

    let msg = if !room.is_full() {
        "waiting in queue"
    } else {
        "game start"
    };

    Json(RoomResponse::ok(msg, room))
}

pub async fn get_room(
    State(manager): State<SharedRoomManager>,
    Path(room_id): Path<String>,
) -> Json<RoomResponse> {
    let mgr = manager.read().await;

    match mgr.get_room(&room_id) {
        Some(room) => Json(RoomResponse::ok("Room found", room.clone())),
        None => Json(RoomResponse::error("Room not found")),
    }
}

pub async fn remove_room(
    State(manager): State<SharedRoomManager>,
    Path(room_id): Path<String>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;

    match mgr.remove_room(&room_id) {
        Ok(room) => Json(RoomResponse::ok("Room removed", room)),
        Err(err) => Json(RoomResponse::error(err)),
    }
}
