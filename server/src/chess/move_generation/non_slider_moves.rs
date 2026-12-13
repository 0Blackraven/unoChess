use crate::chess::{base::{bitboards::Bitboard, castling_permissions::{CastleType, Permissions}, piece::Pieces::{self, King}, rank::RANKS_BB, side::Sides, square::Square}, board::board::Board, move_generation::move_generator::MoveGenerator};

pub struct KingMoves {
    pub quiet_moves: Bitboard,
    pub attacks: Bitboard,
    pub castles: Bitboard,
}

pub struct KnightMoves {
    pub quiet_moves: Bitboard,
    pub attacks: Bitboard,
}

pub struct PawnMoves {
    pub single_push: Bitboard,
    pub double_push: Bitboard,
    pub attacks: Bitboard,
}

impl MoveGenerator{
    pub fn generate_king_moves(&self, board: &Board) -> KingMoves {
        let current_side = board.myself();
        // let oppponent = board.opponent();

        let king_square = board.king_square(current_side);
        let all_empty_squares = board.empty_squares();
        let opponent_team_bitboard = board.opponent_pieces();

        // attacks might get into check
        let mut attacks = self.get_king_initial_mask(king_square.idx());
        let mut quiet_moves = attacks & all_empty_squares;
        attacks = attacks & opponent_team_bitboard;

        // castling
        let castles = generate_castling_moves(board, king_square);

        KingMoves {
            quiet_moves,
            attacks,
            castles,
        }

    }

    pub fn generate_knight_moves(&self, board: &Board, square: usize) -> KnightMoves {
        let current_side = board.myself();
        
        let all_empty_squares = board.empty_squares();
        let opponent_team_bitboard = board.opponent_pieces();

        let mut attacks = self.get_knight_initial_mask(square);
        let mut quiet_moves = attacks & all_empty_squares;
        attacks = attacks & opponent_team_bitboard;

        KnightMoves {
            quiet_moves,
            attacks,
        }

    }

    pub fn generate_pawn_moves(&self, board: &Board, square: Square) -> PawnMoves {
        let mut single_push = Bitboard::empty();
        let mut double_push = Bitboard::empty();

        let current_side = board.myself();
        
        let opponent_team_bitboard = board.opponent_pieces();

        let mut attacks = self.get_pawn_initial_mask(square.idx(), current_side);
        let mut en_passant = get_en_passant(board, attacks);
        attacks = attacks & opponent_team_bitboard;

        attacks = attacks | en_passant;

        match current_side {
            Sides::White => single_push = square.into_bitboard().shl(8),
            Sides::Black => single_push = square.into_bitboard().shr(8)
        }

        single_push = single_push & board.empty_squares();

        match current_side {
            Sides::White => double_push = (single_push & RANKS_BB[2]).shl(8),
            Sides::Black => double_push = (single_push & RANKS_BB[5]).shr(8)
        }

        double_push = double_push & board.empty_squares();

        PawnMoves {
            single_push,
            double_push,
            attacks,
        }

    }

}

fn get_en_passant(board: &Board, attacks: Bitboard) -> Bitboard {
    let mut result = Bitboard::empty();
    if let Some(en_passant_sqaure) = board.game_state.en_passant() {
        if attacks & en_passant_sqaure.into_bitboard() != Bitboard::empty() {
            result = en_passant_sqaure.into_bitboard();
        }
    }

    result
}

fn generate_castling_moves(
    board: &Board,
    king_square: Square,
) -> Bitboard {
    let mut castles = Bitboard::empty();

    let current_side = board.myself();
    let rights = board.game_state.castling_rights;
    let occupied = board.all_occupupied_squares();

    let rooks = board.get_indivisual_piece_square(
        current_side,
        Pieces::Rook,
    );

    let (king_origin, candidates) = match current_side {
        Sides::White => (
            Square::E1,
            [
                (CastleType::WK, Square::H1, Square::G1),
                (CastleType::WQ, Square::A1, Square::C1),
            ],
        ),
        Sides::Black => (
            Square::E8,
            [
                (CastleType::BK, Square::H8, Square::G8),
                (CastleType::BQ, Square::A8, Square::C8),
            ],
        ),
    };

    if king_square != king_origin {
        return castles;
    }

    for (castle_type, rook_square, destination) in candidates {
        let permission =
            Permissions::get_indivisual_permission(&castle_type);

        let has_permission = !(rights & permission).is_empty();

        let rook_exists =
            !(rooks & rook_square.into_bitboard()).is_empty();

        let path_is_empty =
            Permissions::check_occupancy_for_castle(
                occupied,
                castle_type,
            );

        if has_permission && rook_exists && path_is_empty {
            castles |= destination.into_bitboard();
        }
    }

    castles
}