use crate::game::base::bitboards::Bitboard;
use crate::game::base::square::Square;

pub fn print_bitboard(bitboard: u64) {
    const LAST_BIT: u64 = 63;
    for rank in 0..8 {
        for file in (0..8).rev() {
            let mask = 1u64 << (LAST_BIT - (rank * 8) - file);
            let char = if bitboard & mask != 0 { '1' } else { '0' };
            print!("{char} ");
        }
        println!();
    }
}


#[inline(always)]
pub fn next(bitboard: &mut Bitboard) -> Square {
    let square = Square::from(bitboard.trailing_zeros());
    *bitboard ^= Bitboard::new(1) << square as u64;
    square
}
