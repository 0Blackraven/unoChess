use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(tag = "type")]
pub(super) enum Request {
    #[serde(rename = "send_moves")]
    SendMoves { square: u8 },
    #[serde(rename = "movemade")]
    MoveMade { r#move: u32 },
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Response {
    Moves { square: u8, moves: Vec<u32> },
    Move { r#move: u32 },
    Error { message: &'static str },
}
