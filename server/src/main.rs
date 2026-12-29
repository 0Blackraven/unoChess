mod error;
mod socket;
mod chess;
mod room;
mod uno;

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::{
    Router,
    routing::get,
    serve,
};
use socket::init::{SharedGame, websocket_handler};
use tokio::{
    net::TcpListener,
    sync::RwLock,
};

use crate::room::{
    manager::RoomManager,
    routes::room_routes,
};


#[tokio::main]
async fn main() -> Result<()> {
    let room_manager = Arc::new(RwLock::new(RoomManager::new()));

    let app: Router<> = Router::new()
        .route("/", get(|| async {"Chess server is running!!"}))
        .route("/ws", get(websocket_handler).with_state(SharedGame::start()?))
        .nest("/api/rooms", room_routes(room_manager));

    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .context("Failed to bind to address")?;

    println!("Server running on http://127.0.0.1:8080");

    serve(listener, app)
        .await
        .context("axum serve failed")?;

    Ok(())
}
