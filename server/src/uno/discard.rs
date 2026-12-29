use super::{card::Card, uno_manager::UnoManager};

impl UnoManager {
    pub fn top_card(&self) -> Option<Card> {
        self.discard().last().copied()
    }

    pub fn discard_size(&self) -> usize {
        self.discard().len()
    }

}
