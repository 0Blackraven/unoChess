use crate::chess::base::bitboards::Bitboard;
use crate::chess::base::square::Square;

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

#[inline(always)]
pub fn algebraic_square_to_number(sq: &str) -> Option<Square> {
    let sq_bytes = sq.as_bytes();

    if sq_bytes.len() != 2 {
        return None;
    }

    let file = sq_bytes[0].checked_sub(b'a')?;
    let rank = sq_bytes[1].checked_sub(b'1')?;

    if file > 7 || rank > 7 {
        return None;
    }

    Some(Square::from((rank * 8 + file) as usize))
}