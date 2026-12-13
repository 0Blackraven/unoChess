use crate::chess::{base::{bitboards::Bitboard, side::Sides}, board::board::Board, move_generation::init::{init_king_attacks, init_knight_attacks, init_pawn_attacks}};

pub struct MoveGenerator {
    init_king_attacks: [Bitboard; 64],
    init_knight_attacks: [Bitboard; 64],
    init_pawn_attacks: [[Bitboard; 64]; 2],
}

impl MoveGenerator {
    pub fn new() -> Self {
        let mut king_attacks = [Bitboard::new(0); 64];
        let mut knight_attacks = [Bitboard::new(0); 64];
        let mut pawn_attacks = [[Bitboard::new(0); 64]; 2];

        king_attacks = init_king_attacks();
        knight_attacks = init_knight_attacks();
        pawn_attacks = init_pawn_attacks();

        Self { 
            init_king_attacks: king_attacks, 
            init_knight_attacks: knight_attacks, 
            init_pawn_attacks: pawn_attacks 
        }
    }

    pub fn is_square_attacked(&self, board: &Board ,opponent: Sides, square_bitboard: Bitboard)  -> bool {

        let mut attacked = false;
        attacked
    }

    pub fn get_king_initial_mask(&self, square: usize) -> Bitboard {
        self.init_king_attacks[square]
    }

    pub fn get_knight_initial_mask(&self, square: usize) -> Bitboard {
        self.init_knight_attacks[square]
    }

    pub fn get_pawn_initial_mask(&self, square: usize, side: Sides) -> Bitboard {
        let side_index = match side {
            Sides::White => 0,
            Sides::Black => 1,
        };
        self.init_pawn_attacks[side_index][square]
    }

}

impl MoveGenerator{
}