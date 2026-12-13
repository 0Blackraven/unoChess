use crate::chess::base::bitboards::Bitboard;
use crate::chess::base::file::FILES_BB;
use crate::chess::base::rank::RANKS_BB;

pub fn init_king_attacks() -> [Bitboard; 64] {
    let mut king_attacks = [Bitboard::empty(); 64];
    let a_file = FILES_BB[0];
    let h_file = FILES_BB[7];
    let rank_1 = RANKS_BB[0];
    let rank_8 = RANKS_BB[7];

    for i in 0..64 {
        let king = Bitboard::new(1 << i);
        let mut moves = Bitboard::empty();

        moves = moves ^ (king & !a_file).shr(1);
        moves = moves ^ (king & !h_file).shl(1);
        moves = moves ^ (king & !rank_1).shr(8);
        moves = moves ^ (king & !rank_8).shl(8);
        moves = moves ^ (king & !(a_file | rank_1)).shr(9); // SW
        moves = moves ^ (king & !(a_file | rank_8)).shl(7); // NW
        moves = moves ^ (king & !(h_file | rank_1)).shr(7); // SE
        moves = moves ^ (king & !(h_file | rank_8)).shl(9); // NE

        king_attacks[i] = moves;
    }

    king_attacks
}

pub fn init_knight_attacks() -> [Bitboard; 64] {
    let mut knight_attacks = [Bitboard::empty(); 64];
    let a_file = FILES_BB[0];
    let h_file = FILES_BB[7];
    let ab_file = a_file | FILES_BB[1];
    let gh_file = h_file | FILES_BB[6];

    for i in 0..64 {
        let knight = Bitboard::new(1u64 << i);
        let mut moves = Bitboard::empty();

        moves = moves ^ (knight & !ab_file).shr(10);
        moves = moves ^ (knight & !ab_file).shl(6);
        moves = moves ^ (knight & !gh_file).shr(6);
        moves = moves ^ (knight & !gh_file).shl(10);

        moves = moves ^ (knight & !a_file).shr(17);
        moves = moves ^ (knight & !a_file).shl(15);
        moves = moves ^ (knight & !h_file).shr(15);
        moves = moves ^ (knight & !h_file).shl(17);

        knight_attacks[i] = moves;
    }

    knight_attacks
}

pub fn init_pawn_attacks() -> [[Bitboard; 64]; 2] {
    let mut pawn_attacks = [[Bitboard::empty(); 64]; 2];
    let a_file = FILES_BB[0];
    let h_file = FILES_BB[7];

    for i in 0..64 {
        let pawn = Bitboard::new(1 << i);

        // White (side 0)
        let mut white_attacks = Bitboard::empty();
        if i >= 8 && i < 56 {
            white_attacks = white_attacks | (pawn & !a_file).shl(7);
            white_attacks = white_attacks | (pawn & !h_file).shl(9);
        }
        pawn_attacks[0][i] = white_attacks;

        // Black (side 1)
        let mut black_attacks = Bitboard::empty();
        if i >= 8 && i < 56 {
            black_attacks = black_attacks | (pawn & !a_file).shr(9);
            black_attacks = black_attacks | (pawn & !h_file).shr(7);
        }
        pawn_attacks[1][i] = black_attacks;
    }

    pawn_attacks
}
