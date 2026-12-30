use super::{card::Card, uno_manager::UnoManager};
use crate::error::UnoError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Player1,
    Player2,
}

impl UnoManager {
    pub fn get_hand(&self, player: Player) -> &[Card] {
        match player {
            Player::Player1 => &self.player1,
            Player::Player2 => &self.player2,
        }
    }

    pub fn hand_mut(&mut self, player: Player) -> &mut Vec<Card> {
        match player {
            Player::Player1 => &mut self.player1,
            Player::Player2 => &mut self.player2,
        }
    }

    pub fn deal_cards(&mut self, count: usize) {
        for _ in 0..count {
            for player in [Player::Player1, Player::Player2] {
                self.draw_cards(player, 1)
                    .unwrap_or_else(|e| panic!("{}: {e:?}", UnoError::InitialDeal));
            }
        }
    }
}
