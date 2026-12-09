use crate::game::{base::{bitboards::Bitboard, side::Sides}, board::board::Board, move_generation::init::{init_king_attacks, init_knight_attacks, init_pawn_attacks}};

pub struct MoveGenerator {
    king_attacks: [Bitboard; 64],
    knight_attacks: [Bitboard; 64],
    pawn_attacks: [[Bitboard; 64]; 2],
}

impl MoveGenerator {
    pub fn new() -> Self {
        let mut king_attacks = [Bitboard::new(0); 64];
        let mut knight_attacks = [Bitboard::new(0); 64];
        let mut pawn_attacks = [[Bitboard::new(0); 64]; 2];

        king_attacks = init_king_attacks();
        knight_attacks = init_knight_attacks();
        pawn_attacks = init_pawn_attacks();

        Self { king_attacks, knight_attacks, pawn_attacks }
    }

        pub fn is_square_attacked(&self, board: &Board ,opponent: Sides, square_bitboard: Bitboard)  -> bool {

        let mut attacked = false;
        attacked
    }
}

impl MoveGenerator{
}