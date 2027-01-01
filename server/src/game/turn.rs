use anyhow::Result;

use super::{
    gameManager::GameManager,
    gamePhase::{DrawReason, GamePhase, GameResult},
};
use crate::chess::{
    base::piece::Pieces,
    board::gamestate::{FULLMOVE_LIMIT, HALFMOVE_LIMIT},
};

const CARD_ONLY_DRAW_LIMIT: u8 = 6;

pub enum TurnAction {
    ChessMove,
    CardOnly,
    Reverse,
}

impl GameManager {
    pub fn begin_turn(&mut self) {
        // A counter-Reverse can also bring back a position with a captured king.
        if self
            .board
            .get_indivisual_piece_square(self.board.myself(), Pieces::King)
            .is_empty()
        {
            self.phase = GamePhase::KingRecovery;
            if self.last_opponent_action().is_none() || self.get_playable_cards().is_empty() {
                self.phase = GamePhase::GameOver(GameResult::Winner(self.board.opponent()));
            }
            return;
        }

        // Also check the clocks when loading a position already at the limit.
        if let Some(reason) = self.draw_reason() {
            self.phase = GamePhase::GameOver(GameResult::Draw(reason));
            return;
        }
        // Chess mobility is checked only after a matching card is committed.
        self.phase = if self
            .uno
            .get_possible_moves(self.get_active_player())
            .is_empty()
        {
            GamePhase::ForcedDiscard
        } else {
            GamePhase::UnoTurn
        };
    }

    fn draw_reason(&self) -> Option<DrawReason> {
        if self.board.game_state.halfmove_clock >= HALFMOVE_LIMIT {
            Some(DrawReason::HalfmoveLimit)
        } else if self.board.game_state.fullmove_number >= FULLMOVE_LIMIT {
            Some(DrawReason::FullmoveLimit)
        } else if self.consecutive_card_plays >= CARD_ONLY_DRAW_LIMIT {
            Some(DrawReason::CardOnly)
        } else {
            None
        }
    }

    pub fn end_turn(&mut self, action: TurnAction) -> Result<()> {
        let player = self.get_active_player();
        let restored = matches!(action, TurnAction::Reverse) && self.reverse_last_action()?;
        self.phase = GamePhase::TurnComplete;
        self.uno.draw_cards(player, 1)?;

        if restored || matches!(action, TurnAction::ChessMove) {
            self.consecutive_card_plays = 0;
        } else {
            self.consecutive_card_plays += 1;
            // On a card-only turn, expire the target when its originating player acts again.
            if self.board.game_state.is_en_passant_some()
                && self.board.en_passant_target().is_none()
            {
                self.board.clear_en_passant_square();
            }
        }

        // The restored FEN already names the opponent as the active side.
        if !restored {
            self.board.change_side();
        }
        self.begin_turn();
        Ok(())
    }
}
