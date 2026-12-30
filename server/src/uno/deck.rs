use rand::seq::SliceRandom;

use crate::error::UnoError;
use crate::uno::{
    card::{Card, Color},
    uno_manager::UnoManager,
};

impl UnoManager {
    pub fn create_initial_deck() -> Vec<Card> {
        let colours = [Color::Red, Color::Blue, Color::Green, Color::Yellow];
        let mut deck = Vec::with_capacity(76);

        for colour in colours {
            for number in 1..=8 {
                deck.push(Card::Number(colour, number));
                deck.push(Card::Number(colour, number));
            }

            deck.push(Card::Reverse(colour));
            deck.push(Card::DrawTwo(colour));
        }

        for _ in 1..=4 {
            deck.push(Card::Wild);
        }

        deck
    }

    pub fn shuffle_deck(&mut self) {
        self.deck.shuffle(&mut rand::rng());
    }

    pub fn get_card_from_deck(&mut self, count: u8) -> Result<Vec<Card>, UnoError> {
        let count = usize::from(count);
        if count > self.deck.len() {
            if count > self.deck.len() + self.discard.len().saturating_sub(1) {
                return Err(UnoError::InsufficientCards);
            }
            self.add_from_discard();
        }
        let start = self.deck.len() - count;
        Ok(self.deck.drain(start..).rev().collect())
    }

    fn add_from_discard(&mut self) {
        let Some(top_card) = self.discard.pop() else {
            return;
        };
        self.deck.append(&mut self.discard);
        self.discard.push(top_card);
        self.shuffle_deck();
    }
}
