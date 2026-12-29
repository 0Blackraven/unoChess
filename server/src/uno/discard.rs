use super::{card::Card, uno_manager::UnoManager};

impl UnoManager {
    pub(super) fn add_to_discard(&mut self, card: Card) {
        self.discard.push(card);
    }

    pub fn top_card(&self) -> Option<Card> {
        self.discard.last().copied()
    }

    pub fn discard_size(&self) -> usize {
        self.discard.len()
    }
}
