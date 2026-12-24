use crate::chess::base::bitboards::Bitboard;

pub struct MoveGenerator {
    pub init_king_attacks: [Bitboard; 64],
    pub init_knight_attacks: [Bitboard; 64],
    pub init_pawn_attacks: [[Bitboard; 64]; 2],
}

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

pub struct SliderPieceMoves {
    pub quiet_moves: Bitboard,
    pub captures: Bitboard,
}

