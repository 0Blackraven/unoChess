use crate::chess::{
    base::{
        bitboards::Bitboard,
        piece::Pieces,
        rank::Rank,
        side::Sides,
        square::Square,
    },
    util::next,
};
use super::board::Board;

impl Board {
    pub fn reset(&mut self) {
        self.pieces_bitboards = [[Bitboard::new(0); 6]; 2];
        self.sides_bitboards = [Bitboard::new(0); 2];
        self.game_state.clear();
        self.history.clear();
        self.piece_list = Pieces::new_list();
    }

    pub fn myself(&self) -> Sides {
        self.game_state.active_side
    }

    /// A skipped turn can leave a target belonging to the other side.
    pub fn en_passant_target(&self) -> Option<Square> {
        let rank = match self.myself() {
            Sides::White => Rank::R6,
            Sides::Black => Rank::R3,
        };
        self.game_state.en_passant().filter(|target| target.get_rank() == rank)
    }

    pub fn opponent(&self) -> Sides {
        self.game_state.active_side.other()
    }

    pub fn all_occupupied_squares(&self) -> Bitboard {
        self.sides_bitboards[Sides::White as usize] | self.sides_bitboards[Sides::Black as usize]
    }

    pub fn my_pieces(&self)-> Bitboard {
        self.sides_bitboards[self.myself() as usize]
    }

    pub fn opponent_pieces(&self) -> Bitboard {
        self.sides_bitboards[self.opponent() as usize]
    }

    pub fn white_pieces(&self) -> Bitboard {
        self.sides_bitboards[Sides::White as usize]
    }

    pub fn black_pieces(&self) -> Bitboard {
        self.sides_bitboards[Sides::Black as usize]
    }

    pub fn empty_squares(&self) -> Bitboard {
        !self.all_occupupied_squares()
    }

    pub fn get_indivisual_piece_square(&self, side: Sides, piece: Pieces) -> Bitboard {
        self.pieces_bitboards[side as usize][piece as usize]
    }

    pub fn get_all_piece_bitboards_for_side(&self, side: Sides) -> [Bitboard;6] {
        self.pieces_bitboards[side as usize]
    }

    pub fn king_square(&self, side:Sides) -> Square {
        let king_bitboard = self.pieces_bitboards[side as usize][Pieces::King as usize];
        Square::from(king_bitboard)
    }

    pub fn has_bishop_pair(&self, side: Sides) -> bool {
        let mut bishop_bitboard = self.pieces_bitboards[side as usize][Pieces::Bishop as usize];
        let mut light_square = 0;
        let mut dark_sqaure = 0;

        if bishop_bitboard.count_ones() < 2 {
            return false;
        }

        while bishop_bitboard > Bitboard::empty() {
            let square = next(&mut bishop_bitboard);
            if Board::is_square_light(square) {
                light_square += 1;
            } else {
                dark_sqaure += 1;
            }
        }

        light_square == 1 && dark_sqaure == 1
    }

    // pub fn get_square_name(square: Square) -> String {
    //     Square::find_name(square)
    // }

    pub fn get_square_location(square: Square) -> (u8, u8) {
        let file = (square % 8) as u8;
        let rank = (square /8) as u8;

        (file, rank)
    }

    pub fn is_sqaure_in_the_rank(square:Square , rank: u8) -> bool{
        let start = rank * 8;
        let end = start + 7;
        let square_index = square as u8;


        (start..=end).contains(&square_index)
    }

    pub fn get_fourth_rank(side:Sides) -> Rank {
        match side {
            Sides::White => Rank::R4,
            Sides::Black => Rank::R5
        }
    }

    pub const fn promotion_rank(side: Sides) -> Rank {
        match side {
            Sides::White => Rank::R8,
            Sides::Black => Rank::R1,
        }
    }

    pub fn is_square_light(square: Square) -> bool {
        let rank = square/8;
        let is_square_even = ((square as usize) & 1) == 0;
        let is_rank_even = (rank & 1) == 0;

        (is_rank_even && !is_square_even) || (!is_rank_even && is_square_even)
    }

    pub fn pawn_direction(side: Sides) -> i8 {
        match side {
            Sides::Black => -1,
            Sides::White => 1
        }
    }

    pub fn is_white_active(&self) -> bool {
        self.game_state.active_side == Sides::White
    }
    
    pub fn swap_side(&mut self) {
        self.game_state.active_side = match self.game_state.active_side {
            Sides::Black => Sides::White,
            Sides::White => Sides::Black
        };
    }
}