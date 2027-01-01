use std::{collections::HashMap, sync::Arc};

use axum::{
    extract::{
        Path, Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::{IntoResponse, Response as HttpResponse},
};
use serde::Deserialize;
use tokio::{
    sync::{Semaphore, mpsc},
    task::JoinHandle,
};
use uuid::Uuid;

use super::{
    handler::{Delivery, handle_request},
    messages::{GameView, Response},
};
use crate::error::{RoomError, SocketError};
use crate::{
    game::gameManager::GameManager,
    room::manager::SharedRoomManager,
    uno::{card::Card, hand::Player},
};

enum Command {
    Join(Uuid, Player, mpsc::Sender<String>),
    Request(Uuid, String),
    Leave(Uuid),
}

struct Client {
    player: Player,
    outgoing: mpsc::Sender<String>,
}

impl Client {
    fn send(&self, response: &Response) -> bool {
        let Ok(json) = serde_json::to_string(response) else {
            return false;
        };
        self.outgoing.try_send(json).is_ok()
    }

    fn send_state(&self, game: &GameManager, ready: bool, snapshot: bool) -> bool {
        self.send(&Response::State {
            state: GameView::for_client(game, self.player, ready, snapshot),
        })
    }
}

// Only a joining socket needs a position. Its peer already has the board.
fn notify_presence(clients: &mut HashMap<Uuid, Client>, game: &GameManager, joining: Option<Uuid>) {
    let ready = clients.len() == 2;
    clients.retain(|id, client| client.send_state(game, ready, Some(*id) == joining));
    if ready && clients.len() == 1 {
        clients.retain(|_, client| client.send_state(game, false, false));
    }
}

// The room owns the task so deleting a room also closes its live connections.
pub struct RoomGame {
    requests: mpsc::Sender<Command>,
    task: JoinHandle<()>,
    seats: [Arc<Semaphore>; 2],
}

impl Drop for RoomGame {
    fn drop(&mut self) {
        self.task.abort();
    }
}

impl RoomGame {
    pub fn host_connected(&self) -> bool {
        self.seats[0].available_permits() == 0
    }

    pub fn start() -> Self {
        let (requests, mut inbox) = mpsc::channel(64);
        let mut game = GameManager::new();
        let mut clients = HashMap::<Uuid, Client>::new();

        // One task owns both the game and the seat assignments. Each connection
        // has one ordered queue for public events and its own private responses.
        let task = tokio::spawn(async move {
            while let Some(command) = inbox.recv().await {
                match command {
                    Command::Join(id, player, outgoing) => {
                        clients.retain(|_, client| !client.outgoing.is_closed());
                        clients.insert(id, Client { player, outgoing });
                        notify_presence(&mut clients, &game, Some(id));
                    }
                    Command::Leave(id) => {
                        if clients.remove(&id).is_some() {
                            notify_presence(&mut clients, &game, None);
                        }
                    }
                    Command::Request(id, text) => {
                        let Some(client) = clients.get(&id) else {
                            continue;
                        };
                        let ready =
                            clients.len() == 2 && clients.values().all(|c| !c.outgoing.is_closed());
                        let delivery = handle_request(&mut game, client.player, &text, ready)
                            .unwrap_or_else(|error| {
                                Delivery::Private(Response::Error {
                                    message: error.to_string(),
                                })
                            });
                        match delivery {
                            Delivery::Private(response) => {
                                if !client.send(&response) {
                                    clients.remove(&id);
                                    notify_presence(&mut clients, &game, None);
                                }
                            }
                            Delivery::Broadcast(event) => {
                                let snapshot = matches!(
                                    &event,
                                    Response::CardPlayed {
                                        card: Card::Reverse(_)
                                    }
                                );
                                // Drop slow clients instead of silently skipping a move.
                                clients.retain(|_, c| {
                                    c.send(&event) && c.send_state(&game, true, snapshot)
                                });
                                if clients.len() < 2 {
                                    notify_presence(&mut clients, &game, None);
                                }
                            }
                        }
                    }
                }
            }
        });
        Self {
            requests,
            task,
            seats: std::array::from_fn(|_| Arc::new(Semaphore::new(1))),
        }
    }
}

#[derive(Deserialize)]
pub struct ConnectionQuery {
    player_id: String,
}

pub async fn websocket_handler(
    State(rooms): State<SharedRoomManager>,
    Path(room_id): Path<String>,
    Query(query): Query<ConnectionQuery>,
    ws: WebSocketUpgrade,
) -> HttpResponse {
    let (requests, player, seat) = {
        let registry = rooms.read().await;
        let Some(room) = registry.get_room(&room_id) else {
            return (StatusCode::NOT_FOUND, RoomError::NotFound.to_string()).into_response();
        };
        // Bind this connection once. Individual messages cannot change room or seat.
        let Some(player) = room.player_for_id(&query.player_id) else {
            return (StatusCode::FORBIDDEN, RoomError::NotMember.to_string()).into_response();
        };
        // Reserve the seat before upgrading, including concurrent connection attempts.
        let index = match player {
            Player::Player1 => 0,
            Player::Player2 => 1,
        };
        let Ok(seat) = room.game.seats[index].clone().try_acquire_owned() else {
            return (
                StatusCode::CONFLICT,
                RoomError::AlreadyConnected.to_string(),
            )
                .into_response();
        };
        (room.game.requests.clone(), player, seat)
    };
    ws.on_failed_upgrade(|error| eprintln!("{}: {error}", SocketError::UpgradeFailed))
        .on_upgrade(move |socket| async move {
            let _seat = seat;
            if player == Player::Player1 {
                rooms.write().await.set_host_connected(&room_id, true);
            }
            handle_socket(socket, requests, player).await;
            if player == Player::Player1 {
                rooms.write().await.set_host_connected(&room_id, false);
            }
        })
}

async fn handle_socket(mut socket: WebSocket, requests: mpsc::Sender<Command>, player: Player) {
    let id = Uuid::new_v4();
    let (outgoing, mut replies) = mpsc::channel(64);
    if requests
        .send(Command::Join(id, player, outgoing))
        .await
        .is_err()
    {
        return;
    }

    loop {
        tokio::select! {
            reply = replies.recv() => {
                let Some(json) = reply else { break };
                if socket.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
            message = socket.recv() => {
                let text = match message {
                    Some(Ok(Message::Text(text))) => text.to_string(),
                    Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                    _ => continue,
                };
                if requests.send(Command::Request(id, text)).await.is_err() {
                    break;
                }
            }
        }
    }
    let _ = requests.send(Command::Leave(id)).await;
}
