mod error;
mod room;
mod socket;
mod game;
mod util;

use std::sync::Arc;

use room::manager::RoomManager;
use room::routes::room_routes;
use socket::init::websocket_handler;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use anyhow::{Context, Result};
use axum::{
    Router, 
    routing::get, serve
};


#[tokio::main]
async fn main() -> Result<()> {
    let room_manager = Arc::new(RwLock::new(RoomManager::new()));

    let app: Router<> = Router::new()
        .route("/", get(|| async {"Chess server is running!!"}))
        .route("/ws", get(websocket_handler))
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