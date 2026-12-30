use super::{
    card::{Card, Color},
    hand::Player,
};
use crate::error::UnoError;

const STARTING_HAND_SIZE: usize = 5;

// make private
pub struct UnoManager {
    pub active_colour: Option<Color>,
    pub active_number: Option<usize>,
    pub deck: Vec<Card>,
    pub player1: Vec<Card>,
    pub player2: Vec<Card>,
    pub discard: Vec<Card>,
}

impl UnoManager {
    pub fn new() -> Self {
        let mut uno = Self {
            active_colour: None,
            active_number: None,
            deck: Self::create_initial_deck(),
            player1: Vec::with_capacity(STARTING_HAND_SIZE),
            player2: Vec::with_capacity(STARTING_HAND_SIZE),
            discard: Vec::new(),
        };
        uno.shuffle_deck();
        uno.deal_cards(STARTING_HAND_SIZE);
        uno.initialize_discard()
            .unwrap_or_else(|e| panic!("{}: {e:?}", UnoError::InitialDiscard));
        uno
    }

    pub fn get_possible_moves(&self, player: Player) -> Vec<usize> {
        self.get_hand(player)
            .iter()
            .enumerate()
            .filter_map(|(index, card)| self.match_cards(card).then_some(index))
            .collect()
    }

    pub fn draw_cards(&mut self, player: Player, count: u8) -> Result<(), UnoError> {
        let cards = self.get_card_from_deck(count)?;
        self.hand_mut(player).extend(cards);
        Ok(())
    }

    pub fn play_card(&mut self, player: Player, index: usize) -> Result<Card, UnoError> {
        let card = self
            .get_hand(player)
            .get(index)
            .ok_or(UnoError::InvalidCardIndex)?;
        if !self.match_cards(card) {
            return Err(UnoError::InvalidMove);
        }
        let played = self.hand_mut(player).remove(index);
        self.add_to_discard(played);
        Ok(played)
    }
}
