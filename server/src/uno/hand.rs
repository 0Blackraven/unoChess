use super::{
    card::Card,
    uno_manager::{UnoError, UnoManager},
};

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

    fn hand_mut(&mut self, player: Player) -> &mut Vec<Card> {
        match player {
            Player::Player1 => &mut self.player1,
            Player::Player2 => &mut self.player2,
        }
    }

    pub fn hand_size(&self, player: Player) -> usize {
        self.get_hand(player).len()
    }

    pub(super) fn add_cards(&mut self, player: Player, cards: Vec<Card>) {
        self.hand_mut(player).extend(cards);
    }

    pub(super) fn remove_card(&mut self, player: Player, index: usize) -> Result<Card, UnoError> {
        let hand = self.hand_mut(player);
        if index >= hand.len() {
            return Err(UnoError::InvalidCardIndex);
        }
        Ok(hand.remove(index))
    }
}
