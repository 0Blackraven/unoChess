use anyhow::{Result, ensure};

use super::{gamePhase::GamePhase, history::HistoryEntry, turn::TurnAction};
use crate::error::{ChessError, GameError, UnoError};
use crate::{
    chess::{
        base::{side::Sides, square::Square},
        board::board::Board,
        chess_move::{def::ChessMove, get_moves::get_moves},
        move_generation::structs::MoveGenerator,
    },
    uno::{card::Card, hand::Player, uno_manager::UnoManager},
};

pub struct GameManager {
    pub board: Board,
    pub history: Vec<HistoryEntry>,
    pub uno: UnoManager,
    pub move_generator: MoveGenerator,
    pub phase: GamePhase,
    pub current_card: Card,
    pub consecutive_card_plays: u8,
}

impl GameManager {
    pub fn new() -> Self {
        let mut board = Board::new();
        board
            .fen_setup(None)
            .unwrap_or_else(|e| panic!("{}: {e:?}", ChessError::StartingPosition));
        let uno = UnoManager::new();
        let current_card = uno
            .top_card()
            .unwrap_or_else(|| panic!("{}", UnoError::MissingNumberCard));
        let mut game = Self {
            board,
            history: Vec::new(),
            uno,
            move_generator: MoveGenerator::new(),
            phase: GamePhase::UnoTurn,
            current_card,
            consecutive_card_plays: 0,
        };
        game.begin_turn();
        game
    }

    pub fn get_phase(&self) -> &GamePhase {
        &self.phase
    }

    pub fn get_active_player(&self) -> Player {
        match self.board.myself() {
            Sides::White => Player::Player1,
            Sides::Black => Player::Player2,
        }
    }

    pub fn get_playable_cards(&self) -> Vec<usize> {
        let player = self.get_active_player();
        match self.phase {
            GamePhase::UnoTurn => self.uno.get_possible_moves(player),
            GamePhase::KingRecovery => {
                let hand = self.uno.get_hand(player);
                self.uno
                    .get_possible_moves(player)
                    .into_iter()
                    .filter(|&index| matches!(hand[index], Card::Reverse(_)))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    pub fn get_all_moves(&self, from: Square) -> Result<Vec<ChessMove>> {
        ensure!(
            matches!(self.phase, GamePhase::ChessTurn),
            GameError::ExpectedChessMove
        );
        ensure!(
            !(self.get_mask() & from.into_bitboard()).is_empty(),
            GameError::OutsideMask
        );
        Ok(get_moves(&self.move_generator, &self.board, from))
    }

    pub fn make_chess_move(&mut self, encoded: u32) -> Result<()> {
        let from = Square::from(((encoded >> 6) & 63) as usize);
        let mov = self
            .get_all_moves(from)?
            .into_iter()
            .find(|m| m.encoded() == encoded)
            .ok_or(ChessError::InvalidMove)?;
        self.history.push(HistoryEntry::new(&self.board));
        self.board.make(mov, &self.move_generator);
        self.end_turn(TurnAction::ChessMove)
    }
}
