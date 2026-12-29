use super::{card::Card, hand::Player};

const STARTING_HAND_SIZE: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum UnoError {
    InsufficientCards,
    InvalidCardIndex,
}

pub struct UnoManager {
    pub(super) deck: Vec<Card>,
    pub(super) player1: Vec<Card>,
    pub(super) player2: Vec<Card>,
    pub(super) discard: Vec<Card>,
}

impl UnoManager {
    pub fn new() -> Self {
        let mut game = Self {
            deck: Self::create_initial_deck(),
            player1: Vec::with_capacity(STARTING_HAND_SIZE),
            player2: Vec::with_capacity(STARTING_HAND_SIZE),
            discard: Vec::new(),
        };
        game.shuffle_deck();
        game.deal_cards();
        game
    }

    fn deal_cards(&mut self) {
        for _ in 0..STARTING_HAND_SIZE {
            for player in [Player::Player1, Player::Player2] {
                self.draw_cards(player, 1)
                    .expect("The starting deck must cover both hands");
            }
        }
    }

    pub fn draw_cards(&mut self, player: Player, count: u8) -> Result<(), UnoError> {
        let cards = self.get_card_from_deck(count)?;
        self.add_cards(player, cards);
        Ok(())
    }

    pub fn play_card(&mut self, player: Player, index: usize) -> Result<Card, UnoError> {
        let card = self.remove_card(player, index)?;
        self.add_to_discard(card);
        Ok(card)
    }

    pub fn deck(&self) -> &[Card] {
        &self.deck
    }

    pub fn player1(&self) -> &[Card] {
        &self.player1
    }

    pub fn player2(&self) -> &[Card] {
        &self.player2
    }

    pub fn discard(&self) -> &[Card] {
        &self.discard
    }
}
