use std::ops::RangeInclusive;

use crate::error::ChessError;
use crate::chess::base::bitboards::Bitboard;


#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Debug)]
pub enum Rank {
    R1 = 0,
    R2 = 1,
    R3 = 2,
    R4 = 3,
    R5 = 4,
    R6 = 5,
    R7 = 6,
    R8 = 7,
}

pub const RANKS_BB: [Bitboard; 8] = init_ranks_bb();

impl Rank {
    #[inline(always)]
    pub fn range() -> RangeInclusive<u8>{
        RANGE
    }

    #[inline(always)]
    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn into_bitboard(self) -> Bitboard {
        RANKS_BB[self.idx()]
    }
}

impl From<usize> for Rank {
    #[inline(always)]
    fn from(value: usize) -> Self {
        match value {
            0 => Rank::R1,
            1 => Rank::R2,
            2 => Rank::R3,
            3 => Rank::R4,
            4 => Rank::R5,
            5 => Rank::R6,
            6 => Rank::R7,
            7 => Rank::R8,
            _ => panic!("{}", ChessError::RankIndex(value)),
        }
    }
}

const RANGE: RangeInclusive<u8> = (Rank::R1 as u8)..=(Rank::R8 as u8);

const fn init_ranks_bb() -> [Bitboard; 8] {
    const TEMP_BB: Bitboard = Bitboard::new(0xFF);
    let mut ranks: [Bitboard; 8] = [Bitboard::empty(); 8];
    let mut i = 0;
    while i < 8 {
        ranks[i] =TEMP_BB.shl(i as u64 * 8);
        i += 1;
    }
    ranks
}