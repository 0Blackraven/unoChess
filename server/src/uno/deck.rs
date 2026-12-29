use rand::seq::SliceRandom;

use crate::uno::{
    card::{Card, Colour},
    uno_manager::{UnoError, UnoManager},
};

impl UnoManager {
    pub fn create_initial_deck() -> Vec<Card> {
        let colours = [Colour::Red, Colour::Blue, Colour::Green, Colour::Yellow];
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

    pub fn deck_size(&self) -> usize {
        self.deck.len()
    }

    pub(super) fn get_card_from_deck(&mut self, count: u8) -> Result<Vec<Card>, UnoError> {
        let start = self
            .deck
            .len()
            .checked_sub(usize::from(count))
            .ok_or(UnoError::InsufficientCards)?;
        // Draw from the top (the end of the deck) in pop order.
        Ok(self.deck.drain(start..).rev().collect())
    }
}
