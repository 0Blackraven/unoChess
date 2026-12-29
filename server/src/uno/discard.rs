use super::{
    card::Card,
    uno_manager::{UnoError, UnoManager},
};

impl UnoManager {
    pub fn top_card(&self) -> Option<Card> {
        self.discard.last().copied()
    }

    pub(super) fn add_to_discard(&mut self, card: Card) {
        self.active_colour = card.get_colour();
        self.active_number = card.get_number();
        self.discard.push(card);
    }

    pub(super) fn initialize_discard(&mut self) -> Result<(), UnoError> {
        let index = self
            .deck
            .iter()
            .rposition(|card| matches!(card, Card::Number(_, _)))
            .ok_or(UnoError::InsufficientCards)?;
        let first = self.deck.swap_remove(index);
        self.shuffle_deck();
        self.add_to_discard(first);
        Ok(())
    }
}
