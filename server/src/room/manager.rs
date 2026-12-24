use std::{
    collections::HashMap,
    sync::Arc,
};

use tokio::sync::RwLock;

use super::models::{Room, RoomType};

pub type SharedRoomManager = Arc<RwLock<RoomManager>>;

pub struct RoomManager {
    rooms: HashMap<String, Room>,
    random_queue: Vec<String>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self {
            rooms: HashMap::new(),
            random_queue: Vec::new(),
        }
    }
    pub fn create_room(&mut self, room_type: RoomType, player_id: String) -> Room {
        let room = Room::new(room_type.clone(), player_id);

        if room_type == RoomType::Random {
            self.random_queue.push(room.id.clone());
        }

        self.rooms.insert(room.id.clone(), room.clone());
        room
    }

    pub fn join_by_id(
        &mut self,
        room_id: &str,
        player_id: &str,
    ) -> Result<Room, String> {
        let room = self
            .rooms
            .get_mut(room_id)
            .ok_or_else(|| "Room not found".to_string())?;

        if room.is_full() {
            return Err("Room is already full".to_string());
        }

        if room.player1 == player_id {
            return Err("You cannot join your own room".to_string());
        }

        room.player2 = Some(player_id.to_string());

        Ok(room.clone())
    }

    pub fn join_random(&mut self, player_id: &str) -> Room {
        let match_index = self.random_queue.iter().position(|room_id| {
            if let Some(room) = self.rooms.get(room_id) {
                !room.is_full() && room.player1 != player_id
            } else {
                false
            }
        });

        if let Some(idx) = match_index {
            let room_id = self.random_queue.remove(idx);
            let room = self.rooms.get_mut(&room_id).unwrap();
            room.player2 = Some(player_id.to_string());
            room.clone()
        } else {
            self.create_room(RoomType::Random, player_id.to_string())
        }
    }

    pub fn create_ai_room(&mut self, player_id: String) -> Room {
        self.create_room(RoomType::Ai, player_id)
    }

    pub fn get_room(&self, room_id: &str) -> Option<&Room> {
        self.rooms.get(room_id)
    }

    pub fn remove_room(&mut self, room_id: &str) -> Result<Room, String> {
        self.random_queue.retain(|id| id != room_id);

        self.rooms
            .remove(room_id)
            .ok_or_else(|| "Room not found".to_string())
    }
}
