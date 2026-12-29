use super::{card::Card, uno_manager::UnoManager};

impl UnoManager {
    pub(super) fn match_cards(&self, card: &Card) -> bool {
        // Until Wild colour selection is implemented, an unset colour accepts any card.
        matches!(card, Card::Wild)
            || self.active_colour.is_none()
            || card.get_colour() == self.active_colour
            || self
                .active_number
                .is_some_and(|n| card.get_number() == Some(n))
            || matches!(
                (card, self.top_card()),
                (Card::Reverse(_), Some(Card::Reverse(_)))
                    | (Card::DrawTwo(_), Some(Card::DrawTwo(_)))
            )
    }
}
