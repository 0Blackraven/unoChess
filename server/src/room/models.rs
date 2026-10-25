use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RoomType {
    Private,  
    Random,   
    Ai,       
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Room {
    pub id: String,
    pub game_id: String,
    pub room_type: RoomType,
    pub player1: String,
    pub player2: Option<String>,        
    pub created_at: u64,              
}

impl Room {
    pub fn new(room_type: RoomType, player1: String) -> Self {
        let id = Uuid::new_v4().to_string();
        let game_id = Uuid::new_v4().to_string();

        let player2 = match room_type {
            RoomType::Ai => Some("AI".to_string()),
            _ => None,
        };

        Room {
            id,
            game_id,
            room_type,
            player1,
            player2,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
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
    pub room: Option<Room>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ws_url: Option<String>,
}

impl RoomResponse {
    pub fn ok(message: impl Into<String>, room: Room) -> Self {
        let ws_url = format!("/ws/{}", room.id);
        Self {
            success: true,
            message: message.into(),
            room: Some(room),
            ws_url: Some(ws_url),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            success: false,
            message: message.into(),
            room: None,
            ws_url: None,
        }
    }
}
