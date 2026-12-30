use anyhow::Result;

use super::{
    gameManager::GameManager,
    gamePhase::{DrawReason, GamePhase, GameResult},
};
use crate::chess::board::gamestate::{FULLMOVE_LIMIT, HALFMOVE_LIMIT};

const CARD_ONLY_DRAW_LIMIT: u8 = 6;

pub enum TurnAction {
    ChessMove,
    CardOnly,
    Reverse,
}

impl GameManager {
    pub fn begin_turn(&mut self) {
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
        self.phase = GamePhase::TurnComplete;
        let player = self.get_active_player();
        self.uno.draw_cards(player, 1)?;

        // Board::make clears the old target and may set a new one. On a card-only
        // turn, expire the old target only when its originating player acts again.
        if !matches!(action, TurnAction::ChessMove)
            && self.board.game_state.is_en_passant_some()
            && self.board.en_passant_target().is_none()
        {
            self.board.clear_en_passant_square();
        }

        self.consecutive_card_plays = match action {
            TurnAction::ChessMove | TurnAction::Reverse => 0,
            TurnAction::CardOnly => self.consecutive_card_plays + 1,
        };

        if self.board.is_king_dead() {
            // King recovery is deferred until Reverse is implemented.
            self.phase = GamePhase::GameOver(GameResult::Winner(self.board.myself()));
        } else {
            self.board.change_side();
            self.begin_turn();
        }
        Ok(())
    }
}
