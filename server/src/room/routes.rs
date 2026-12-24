use axum::{
    Router,
    routing::{get, post},
};

use super::{
    handlers,
    manager::SharedRoomManager,
};

pub fn room_routes(manager: SharedRoomManager) -> Router {
    Router::new()
        .route("/create", post(handlers::create_room))
        .route("/join",   post(handlers::join_room))
        .route("/random", post(handlers::join_random))
        .route("/{room_id}", get(handlers::get_room).delete(handlers::remove_room))
        .with_state(manager)
}
