mod socket;

use socket::init::websocket_handler;
use tokio::net::TcpListener;
use anyhow::{Context, Result};
use axum::{
    Router, 
    routing::get, serve
};


#[tokio::main]
async fn main() -> Result<()> {
    let app: Router<> = Router::new()
        .route("/", get(|| async {"Chess server is running!!"}))
        .route("/ws", get(websocket_handler));

    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .context("Failed to bind to address")?;
    
    serve(listener, app)
        .await
        .context("axum serve failed")?;

    Ok(())
}