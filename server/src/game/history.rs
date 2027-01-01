use anyhow::Result;

use super::gameManager::GameManager;
use crate::chess::{base::side::Sides, board::board::Board};

pub struct HistoryEntry {
    pub fen: String,
    pub side: Sides,
}

impl HistoryEntry {
    pub fn new(board: &Board) -> Self {
        Self {
            fen: board.create_fen(),
            side: board.myself(),
        }
    }
}

impl GameManager {
    pub fn last_opponent_action(&self) -> Option<usize> {
        let opponent = self.board.opponent();
        self.history
            .iter()
            .rposition(|entry| entry.side == opponent)
    }

    pub fn reverse_last_action(&mut self) -> Result<bool> {
        let Some(index) = self.last_opponent_action() else {
            return Ok(false);
        };

        let before_reverse = HistoryEntry::new(&self.board);
        self.board.fen_setup(Some(&self.history[index].fen))?;

        // Drop dependent moves. A counter-Reverse restores the whole position.
        self.history.truncate(index);
        self.history.push(before_reverse);
        Ok(true)
    }
}
