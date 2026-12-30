use crate::error::RoomError;
use std::{collections::HashMap, sync::Arc};

use tokio::sync::RwLock;

use super::models::{Room, RoomType};

pub type SharedRoomManager = Arc<RwLock<RoomManager>>;

#[derive(Default)]
pub struct RoomManager {
    rooms: HashMap<String, Room>,
    random_queue: Vec<String>,
}

impl RoomManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn create_room(
        &mut self,
        room_type: RoomType,
        player_id: String,
    ) -> Result<&Room, RoomError> {
        if player_id.trim().is_empty() {
            return Err(RoomError::MissingPlayerId);
        }
        if room_type == RoomType::Random {
            return self.join_random(&player_id);
        }
        Ok(self.insert_room(Room::new(room_type, player_id)))
    }

    fn insert_room(&mut self, room: Room) -> &Room {
        if room.room_type == RoomType::Random {
            self.random_queue.push(room.id.clone());
        }
        self.rooms.entry(room.id.clone()).or_insert(room)
    }

    pub fn join_by_id(&mut self, room_id: &str, player_id: &str) -> Result<(), RoomError> {
        if player_id.trim().is_empty() {
            return Err(RoomError::MissingPlayerId);
        }
        let room = self.rooms.get_mut(room_id).ok_or(RoomError::NotFound)?;
        if room.is_full() {
            return Err(RoomError::Full);
        }
        if room.player1 == player_id {
            return Err(RoomError::OwnRoom);
        }

        room.player2 = Some(player_id.to_owned());
        self.random_queue.retain(|id| id != room_id);
        Ok(())
    }

    pub fn join_random(&mut self, player_id: &str) -> Result<&Room, RoomError> {
        if player_id.trim().is_empty() {
            return Err(RoomError::MissingPlayerId);
        }

        // Retrying matchmaking should return the original waiting room.
        if let Some(id) = self.random_queue.iter().find(|id| {
            self.rooms
                .get(*id)
                .is_some_and(|room| room.player1 == player_id)
        }) {
            return self.rooms.get(id).ok_or(RoomError::NotFound);
        }

        if let Some(id) = self.random_queue.first().cloned() {
            self.join_by_id(&id, player_id)?;
            return self.rooms.get(&id).ok_or(RoomError::NotFound);
        }

        Ok(self.insert_room(Room::new(RoomType::Random, player_id.to_owned())))
    }

    pub fn get_room(&self, room_id: &str) -> Option<&Room> {
        self.rooms.get(room_id)
    }

    pub fn remove_room(&mut self, room_id: &str) -> Result<(), RoomError> {
        self.rooms.remove(room_id).ok_or(RoomError::NotFound)?;
        self.random_queue.retain(|id| id != room_id);
        Ok(())
    }
}
