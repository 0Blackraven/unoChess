use crate::chess::base::bitboards::Bitboard;

pub const DIAGONALS_BB: [Bitboard; 15] = {
    let mut diagonals = [Bitboard::empty(); 15];
    let mut i = 0;

    while i < 64 {
        let rank = i / 8;
        let file = i % 8;

        let index = rank + 7 - file;

        diagonals[index] = Bitboard::new(
            diagonals[index].as_u64() | (1u64 << i)
        );

        i += 1;
    }

    diagonals
};

pub const ANTI_DIAGONALS_BB: [Bitboard; 15] = {
    let mut diagonals = [Bitboard::empty(); 15];
    let mut i = 0;

    while i < 64 {
        let rank = i / 8;
        let file = i % 8;

        let index = rank + file;

        diagonals[index] = Bitboard::new(
            diagonals[index].as_u64() | (1u64 << i)
        );

        i += 1;
    }

    diagonals
};