use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::RoomError, socket::init::RoomGame, uno::hand::Player};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RoomType {
    Private,
    Random,
    Ai,
}

pub struct Room {
    pub id: String,
    // pub game_id: String,
    pub room_type: RoomType,
    pub player1: String,
    pub player2: Option<String>,
    pub created_at: u64,
    pub game: RoomGame,
}

impl Room {
    pub fn new(room_type: RoomType, player1: String) -> Self {
        let id = Uuid::new_v4().to_string();
        // let game_id = Uuid::new_v4().to_string();

        let player2 = match room_type {
            RoomType::Ai => Some("AI".to_string()),
            _ => None,
        };

        Room {
            id,
            // game_id,
            room_type,
            player1,
            player2,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            game: RoomGame::start(),
        }
    }

    pub fn player_for_id(&self, id: &str) -> Option<Player> {
        if self.player1 == id {
            Some(Player::Player1)
        } else if self.room_type != RoomType::Ai && self.player2.as_deref() == Some(id) {
            Some(Player::Player2)
        } else {
            None
        }
    }

    pub fn is_full(&self) -> bool {
        self.player2.is_some()
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateRoomRequest {
    pub player_id: String,
    pub room_type: RoomType,
}

#[derive(Debug, Deserialize)]
pub struct JoinRoomRequest {
    pub player_id: String,
    pub room_id: String,
}

#[derive(Debug, Deserialize)]
pub struct JoinRandomRequest {
    pub player_id: String,
}

#[derive(Debug, Serialize)]
pub struct RoomResponse {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room_id: Option<String>,
}

impl RoomResponse {
    pub fn ok(message: impl Into<String>, room_id: impl Into<String>) -> Self {
        Self {
            success: true,
            message: message.into(),
            room_id: Some(room_id.into()),
        }
    }

    pub fn error(message: RoomError) -> Self {
        Self {
            success: false,
            message: message.to_string(),
            room_id: None,
        }
    }
}
