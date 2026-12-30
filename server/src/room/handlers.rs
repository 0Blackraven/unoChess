use crate::error::RoomError;
use axum::{
    Json,
    extract::{Path, State},
};

use super::{manager::SharedRoomManager, models::*};

fn matchmaking_response(result: Result<&Room, RoomError>) -> Json<RoomResponse> {
    let room = match result {
        Ok(room) => room,
        Err(error) => return Json(RoomResponse::error(error)),
    };
    let message = match room.room_type {
        RoomType::Ai => "AI room created",
        RoomType::Random if room.is_full() => "Opponent found",
        RoomType::Random => "Waiting in queue",
        RoomType::Private => "Waiting for opponent to join",
    };
    Json(RoomResponse::ok(message, &room.id))
}

pub async fn create_room(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<CreateRoomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;
    matchmaking_response(mgr.create_room(body.room_type, body.player_id))
}

pub async fn join_room(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<JoinRoomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;
    match mgr.join_by_id(&body.room_id, &body.player_id) {
        Ok(()) => Json(RoomResponse::ok("Joined room", body.room_id)),
        Err(error) => Json(RoomResponse::error(error)),
    }
}

pub async fn join_random(
    State(manager): State<SharedRoomManager>,
    Json(body): Json<JoinRandomRequest>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;
    matchmaking_response(mgr.join_random(&body.player_id))
}

pub async fn get_room(
    State(manager): State<SharedRoomManager>,
    Path(room_id): Path<String>,
) -> Json<RoomResponse> {
    let mgr = manager.read().await;
    match mgr.get_room(&room_id) {
        Some(_) => Json(RoomResponse::ok("Room found", room_id)),
        None => Json(RoomResponse::error(RoomError::NotFound)),
    }
}

pub async fn remove_room(
    State(manager): State<SharedRoomManager>,
    Path(room_id): Path<String>,
) -> Json<RoomResponse> {
    let mut mgr = manager.write().await;
    match mgr.remove_room(&room_id) {
        Ok(()) => Json(RoomResponse::ok("Room removed", room_id)),
        Err(error) => Json(RoomResponse::error(error)),
    }
}
