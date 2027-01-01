mod chess;
mod error;
mod game;
mod room;
mod rules;
mod socket;
mod uno;

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::{Router, http::Method, routing::get, serve};
use socket::init::websocket_handler;
use tokio::{net::TcpListener, sync::RwLock};
use tower_http::cors::{Any, CorsLayer};

use crate::error::ServerError;
use crate::room::{manager::RoomManager, routes::room_routes};

#[tokio::main]
async fn main() -> Result<()> {
    let room_manager = Arc::new(RwLock::new(RoomManager::new()));
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::HEAD, Method::POST, Method::DELETE])
        .allow_headers(Any);

    let app: Router = Router::new()
        .route("/", get(|| async { "Chess server is running!!" }))
        .route(
            "/ws/{room_id}",
            get(websocket_handler).with_state(room_manager.clone()),
        )
        .nest("/api/rooms", room_routes(room_manager))
        .layer(cors);

    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());

    let listener = TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .context(ServerError::Bind)?;

    println!("Server running on http://127.0.0.1:8080");

    serve(listener, app).await.context(ServerError::Serve)?;

    Ok(())
}
