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

    pub fn deck_size(&self) -> usize {
        self.deck().len()
    }
}
