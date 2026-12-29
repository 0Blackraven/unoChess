use super::{card::Card, uno_manager::UnoManager};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Player1,
    Player2,
}

impl UnoManager {
    pub fn get_hand(&self, player: Player) -> &[Card] {
        match player {
            Player::Player1 => self.player1(),
            Player::Player2 => self.player2(),
        }
    }

    pub fn hand_size(&self, player: Player) -> usize {
        self.get_hand(player).len()
    }
}
