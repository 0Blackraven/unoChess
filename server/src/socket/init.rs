use axum::{
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::IntoResponse,
};
use tokio::sync::{broadcast, mpsc, oneshot};

use super::{handler::handle_request, messages::Response};
use crate::chess::{board::board::Board, move_generation::structs::MoveGenerator};

struct Command {
    text: String,
    reply: oneshot::Sender<Option<Response>>,
}

#[derive(Clone)]
pub struct SharedGame {
    requests: mpsc::Sender<Command>,
    moves: broadcast::Sender<u32>,
}

impl SharedGame {
    pub fn start() -> anyhow::Result<Self> {
        let mut board = Board::new();
        board.fen_setup(None)?;
        let generator = MoveGenerator::new();
        let (requests, mut inbox) = mpsc::channel::<Command>(64);
        let (moves, _) = broadcast::channel(512);
        let updates = moves.clone();

        // Only this task owns the board. Process every client's requests in order.
        tokio::spawn(async move {
            while let Some(command) = inbox.recv().await {
                let response = handle_request(&mut board, &generator, &command.text);
                let private_reply = match response {
                    Response::Move { r#move: encoded } => {
                        // The sender also receives the broadcast, so don't echo it twice.
                        let _ = updates.send(encoded);
                        None
                    }
                    other => Some(other),
                };
                let _ = command.reply.send(private_reply);
            }
        });

        Ok(Self { requests, moves })
    }
}

pub async fn websocket_handler(
    State(game): State<SharedGame>,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    let updates = game.moves.subscribe();
    ws.on_failed_upgrade(|error| eprintln!("WebSocket upgrade failed: {error}"))
        .on_upgrade(move |socket| handle_socket(socket, game.requests, updates))
}

async fn handle_socket(
    mut socket: WebSocket,
    requests: mpsc::Sender<Command>,
    mut updates: broadcast::Receiver<u32>,
) {
    loop {
        let response = tokio::select! {
            biased;
            update = updates.recv() => {
                let Ok(encoded) = update else { break };
                Response::Move { r#move: encoded }
            }
            message = socket.recv() => {
                let text = match message {
                    Some(Ok(Message::Text(text))) => text.to_string(),
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => continue,
                };
                let (reply, result) = oneshot::channel();
                if requests.send(Command { text, reply }).await.is_err() {
                    break;
                }
                match result.await {
                    Ok(Some(response)) => response,
                    Ok(None) => continue,
                    Err(_) => break,
                }
            }
        };
        let Ok(json) = serde_json::to_string(&response) else {
            break;
        };
        if socket.send(Message::Text(json.into())).await.is_err() {
            break;
        }
    }
}
