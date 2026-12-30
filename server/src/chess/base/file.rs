use std::ops::RangeInclusive;

use crate::error::ChessError;
use crate::chess::base::bitboards::Bitboard;

#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Debug)]
pub enum File {
    A = 0,
    B = 1,
    C = 2,
    D = 3,
    E = 4,
    F = 5,
    G = 6,
    H = 7,
}

pub const FILES_BB: [Bitboard; 8] = init_files_bb();

impl File {
    #[inline(always)]
    pub fn range() -> RangeInclusive<u8> {
        RANGE
    }

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn into_bitboard(self) -> Bitboard {
        FILES_BB[self.idx()]
    }
    
}

impl From<usize> for File {
    #[inline(always)]
    fn from(value: usize) -> Self {
        match value {
            0 => File::A,
            1 => File::B,
            2 => File::C,
            3 => File::D,
            4 => File::E,
            5 => File::F,
            6 => File::G,
            7 => File::H,
            _ => panic!("{}", ChessError::FileIndex(value)),
        }
    }
}

const fn init_files_bb() -> [Bitboard; 8] {
    const TEMP_BB: Bitboard = Bitboard::new(0x0101010101010101);
    let mut files: [Bitboard; 8] = [Bitboard::empty(); 8];
    let mut i = 0;
    while i < 8 {
        files[i] = TEMP_BB.shl(i as u64);
        i += 1;
    }

    files
}

const RANGE: RangeInclusive<u8> = (File::A as u8)..=(File::H as u8);