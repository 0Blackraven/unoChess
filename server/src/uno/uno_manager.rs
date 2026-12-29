use rand::seq::SliceRandom;

use crate::uno::card::Color;

use super::{card::Card, hand::Player};

const STARTING_HAND_SIZE: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub enum UnoError {
    InsufficientCards,
    InvalidCardIndex,
}

pub struct UnoManager {
    active_colour: Option<Color>,
    deck: Vec<Card>,
    player1: Vec<Card>,
    player2: Vec<Card>,
    discard: Vec<Card>,
}

impl UnoManager {
    pub fn new() -> Self {
        let mut uno = Self {
            active_colour: None,
            deck: Self::create_initial_deck(),
            player1: Vec::with_capacity(STARTING_HAND_SIZE),
            player2: Vec::with_capacity(STARTING_HAND_SIZE),
            discard: Vec::new(),
        };
        uno.shuffle_deck();
        uno.deal_cards();
        uno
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

    pub fn get_active_colour(&self) -> Option<Color> {
        self.active_colour
    }

    pub fn match_colour(&self, card: &Card) -> bool {
        match card {
            Card::Wild => true,
            _ => card.get_colour() == self.get_active_colour(),
        }
    }
    pub fn shuffle_deck(&mut self) {
        self.deck.shuffle(&mut rand::rng());
    }

    fn get_card_from_deck(&mut self, count: u8) -> Result<Vec<Card>, UnoError> {
        let count = usize::from(count);

        if self.deck.len() < count {
            self.add_from_discard();
        }

        let start = self
            .deck
            .len()
            .checked_sub(count)
            .ok_or(UnoError::InsufficientCards)?;

        Ok(self.deck.drain(start..).rev().collect())
    }

    fn hand_mut(&mut self, player: Player) -> &mut Vec<Card> {
        match player {
            Player::Player1 => &mut self.player1,
            Player::Player2 => &mut self.player2,
        }
    }

    fn add_cards(&mut self, player: Player, cards: Vec<Card>) {
        self.hand_mut(player).extend(cards);
    }

    fn remove_card(&mut self, player: Player, index: usize) -> Result<Card, UnoError> {
        let hand = self.hand_mut(player);
        if index >= hand.len() {
            return Err(UnoError::InvalidCardIndex);
        }
        Ok(hand.remove(index))
    }

    fn add_to_discard(&mut self, card: Card) {
        self.discard.push(card);
    }

    pub fn add_to_deck(&mut self, card: Card) {
        self.discard.push(card);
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

    pub fn initialize_discard(&mut self) -> Result<(), UnoError> {
        let card = self.deck.pop().ok_or(UnoError::InsufficientCards)?;

        self.active_colour = card.get_colour();
        self.discard.push(card);

        Ok(())
    }

    pub fn add_from_discard(&mut self) {
        let Some(top_card) = self.discard.pop() else {
            return;
        };

        self.deck.append(&mut self.discard);
        self.discard.push(top_card);

        self.shuffle_deck();
    }
}
