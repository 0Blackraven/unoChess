use super::{
    card::{Card, Color},
    hand::Player,
};

const STARTING_HAND_SIZE: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum UnoError {
    InsufficientCards,
    InvalidCardIndex,
    InvalidMove,
}

// make private
pub struct UnoManager {
    pub(super) active_colour: Option<Color>,
    pub(super) active_number: Option<u8>,
    pub(super) deck: Vec<Card>,
    pub(super) player1: Vec<Card>,
    pub(super) player2: Vec<Card>,
    pub(super) discard: Vec<Card>,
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
            .expect("The starting deck must contain a number card after dealing");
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
