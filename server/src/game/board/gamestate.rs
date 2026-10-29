use crate::game::base::{bitboards::Bitboard, side::Sides, square::Square};

#[derive(Clone, Copy)]
pub struct GameState {
    pub active_side: Sides,
    pub castling_rights: Bitboard,
    pub en_passant: Option<Square>,
    pub zobrist_key: u64,
    pub halfmove_clock: u8,
    pub fullmove_number: u16,
    pub phase: i32,
    // eval_base: 
}