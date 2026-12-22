use crate::chess::{base::{bitboards::Bitboard, side::Sides, square::Square}, board::board::Board, constants::{ANTI_DIAGONALS_BB, DIAGONALS_BB}, move_generation::move_generator::MoveGenerator};

pub struct SliderPieceMoves{
    quiet_moves: Bitboard,
    captures: Bitboard
}

impl MoveGenerator{
    pub fn generate_rook_moves (&self, board: &Board, square: Square) -> SliderPieceMoves {
        let all_empty_squares: Bitboard = board.empty_squares();
        let rank = square.get_rank();
        let file = square.get_file();
        let rank_bb = rank.into_bitboard();
        let file_bb = file.into_bitboard();

        let temp_moves = slider_moves(board, square, rank_bb) | slider_moves(board, square, file_bb);

        let quiet_moves = temp_moves & all_empty_squares;
        let captures = temp_moves & board.opponent_pieces();

        SliderPieceMoves { 
            quiet_moves, 
            captures 
        }
    }
    
    pub fn generate_bishop_moves (&self, board: &Board, square: Square) -> SliderPieceMoves {
        let all_empty_squares = board.empty_squares();
        let rank = square.idx() / 8;
        let file = square.idx() % 8;

        let anti_diagonal_bitboard = ANTI_DIAGONALS_BB[rank + file];
        let diagonal_bitboard = DIAGONALS_BB[rank + 7 - file];

        let temp_bb = slider_moves(board, square, diagonal_bitboard) | slider_moves(board, square, anti_diagonal_bitboard);

        let quiet_moves = temp_bb & all_empty_squares;
        let captures = temp_bb & board.opponent_pieces();

        SliderPieceMoves { 
            quiet_moves, 
            captures
        }
    }

    pub fn generate_queen_moves (&self, board: &Board, square: Square) -> SliderPieceMoves {
        let bishop_moves = self.generate_bishop_moves(board, square);
        let rook_moves = self.generate_rook_moves(board, square);

        SliderPieceMoves { 
            quiet_moves: bishop_moves.quiet_moves | rook_moves.quiet_moves, 
            captures: bishop_moves.captures | rook_moves.captures 
        }
    }
    
}

fn slider_moves(board: &Board, square: Square, mask: Bitboard) -> Bitboard {
    let occupied_squares_mask = board.all_occupupied_squares() & mask;
    let curr_position = square.into_bitboard();

    let mut moves = Bitboard::empty();
    let mut negatives = occupied_squares_mask ^ (occupied_squares_mask.reverse_bits() - curr_position.reverse_bits().shl(1)).reverse_bits();

    moves = occupied_squares_mask ^ (occupied_squares_mask - (curr_position.shl(1)));
    moves &= mask;

    negatives &= mask;
    negatives &= curr_position - Bitboard::new(1);

    moves |= negatives;

    moves
}