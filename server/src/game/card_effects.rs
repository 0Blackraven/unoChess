use anyhow::{Result, ensure};

use crate::error::{GameError, UnoError};
use crate::{
    chess::{
        base::{bitboards::Bitboard, file::FILES_BB, rank::RANKS_BB, square::Square},
        chess_move::get_moves::get_moves,
    },
    game::{gameManager::GameManager, gamePhase::GamePhase, turn::TurnAction},
    uno::card::{Card, Color},
};

impl GameManager {
    pub fn play_card(&mut self, index: usize) -> Result<Card> {
        ensure!(
            matches!(self.phase, GamePhase::UnoTurn | GamePhase::KingRecovery),
            GameError::ExpectedCard
        );
        let player = self.get_active_player();
        if matches!(self.phase, GamePhase::KingRecovery) {
            ensure!(
                matches!(self.uno.get_hand(player).get(index), Some(Card::Reverse(_))),
                GameError::ReverseRequired
            );
        }
        let card = self.uno.play_card(player, index)?;
        self.current_card = card;
        self.apply_card_effect()?;
        Ok(card)
    }

    fn apply_card_effect(&mut self) -> Result<()> {
        match self.current_card {
            Card::Number(_, _) => self.begin_chess_action(),
            Card::Wild => self.phase = GamePhase::WildTurn,
            Card::DrawTwo(_) => self.phase = GamePhase::DrawTwoTurn,
            Card::Reverse(_) => return self.end_turn(TurnAction::Reverse),
        }
        Ok(())
    }

    pub fn get_mask(&self) -> Bitboard {
        match self.current_card {
            Card::Number(_, n @ 1..=8) => RANKS_BB[n - 1] | FILES_BB[n - 1],
            Card::Wild => Bitboard::new(u64::MAX),
            _ => Bitboard::empty(),
        }
    }

    fn has_available_moves(&self) -> bool {
        let mut origins = self.board.my_pieces() & self.get_mask();
        while let Some(index) = origins.pop_LSB_from_bitboard() {
            if !get_moves(&self.move_generator, &self.board, Square::from(index)).is_empty() {
                return true;
            }
        }
        false
    }

    fn begin_chess_action(&mut self) {
        self.phase = if self.has_available_moves() {
            GamePhase::ChessTurn
        } else {
            GamePhase::SkipChessTurn
        };
    }

    pub fn choose_colour(&mut self, colour: Color) -> Result<()> {
        ensure!(
            matches!(self.phase, GamePhase::WildTurn),
            GameError::ExpectedColour
        );
        self.uno.active_colour = Some(colour);
        self.begin_chess_action();
        Ok(())
    }

    pub fn confirm_skip(&mut self) -> Result<()> {
        ensure!(
            matches!(self.phase, GamePhase::SkipChessTurn),
            GameError::CannotSkip
        );
        self.end_turn(TurnAction::CardOnly)?;
        Ok(())
    }

    pub fn discard_two(&mut self, first: usize, second: usize) -> Result<[Card; 2]> {
        ensure!(
            matches!(self.phase, GamePhase::DrawTwoTurn),
            GameError::ExpectedExchange
        );
        let player = self.get_active_player();
        let hand = self.uno.hand_mut(player);
        ensure!(
            first != second && first < hand.len() && second < hand.len(),
            GameError::InvalidExchange
        );

        let a = hand.remove(first);
        let b = hand.remove(if second > first { second - 1 } else { second });
        for card in [a, b] {
            // An extra Wild keeps the preceding colour without activating Wild.
            let colour = card.get_colour().or(self.uno.active_colour);
            self.uno.add_to_discard(card);
            self.uno.active_colour = colour;
            self.current_card = card;
        }

        // The regular end-of-turn replacement is separate from this exchange.
        self.uno.draw_cards(player, 2)?;
        self.end_turn(TurnAction::CardOnly)?;
        Ok([a, b])
    }

    pub fn forced_discard(&mut self, index: usize) -> Result<Card> {
        ensure!(
            matches!(self.phase, GamePhase::ForcedDiscard),
            GameError::ExpectedDiscard
        );
        let player = self.get_active_player();
        ensure!(
            self.uno.get_possible_moves(player).is_empty(),
            GameError::MatchingCardAvailable
        );
        let top = self
            .uno
            .discard
            .len()
            .checked_sub(1)
            .ok_or(UnoError::EmptyDiscard)?;
        let hand = self.uno.hand_mut(player);
        ensure!(index < hand.len(), UnoError::InvalidCardIndex);
        let card = hand.remove(index);
        // Keep the previous top card and all matching state intact.
        self.uno.discard.insert(top, card);
        self.end_turn(TurnAction::CardOnly)?;
        Ok(card)
    }
}
