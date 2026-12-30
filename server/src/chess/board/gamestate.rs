use crate::chess::{
    base::{
        bitboards::Bitboard,
        side::Sides,
        square::Square,
    },
    chess_move::def::ChessMove,
};

pub const HALFMOVE_LIMIT: u8 = 100;
pub const FULLMOVE_LIMIT: u16 = 2048;

#[derive(Clone, Copy)]
pub struct GameState {
    pub active_side: Sides,
    pub castling_rights: Bitboard,
    en_passant: Option<Square>,
    pub zobrist_key: u64,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
    pub phase: i32,
    pub next_move: ChessMove
}

impl GameState {
    pub fn reset_halfmove_clock(&mut self) {
        self.halfmove_clock = 0
    }

    pub fn increment_halfmove(&mut self) {
        self.halfmove_clock += 1
    }

    pub fn set_en_passant_square(&mut self, square: Square) {
        self.en_passant = Some(square);
    }

    pub fn reset_en_passant_sqaure(&mut self) {
        self.en_passant = None;
    }

    pub fn is_en_passant_some(&self) -> bool {
        self.en_passant.is_some()
    }

    pub fn en_passant(&self) -> Option<Square> {
        self.en_passant
    }

    pub fn new() -> Self {
        Self {
            active_side: Sides::White,
            castling_rights: Bitboard::empty(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 0,
            zobrist_key: 0,
            phase: 0,
            next_move: ChessMove::new_empty()
        }
    }

    pub fn clear(&mut self) {
        self.active_side = Sides::White;
        self.castling_rights = Bitboard::empty();
        self.en_passant = None;
        self.halfmove_clock = 0;
        self.fullmove_number = 0;
        self.zobrist_key = 0;
        self.phase = 0;
        self.next_move = ChessMove::new_empty();
    }
    
}
