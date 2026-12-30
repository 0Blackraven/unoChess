use std::ops::{Div, Rem};

use crate::error::ChessError;
use crate::chess::base::{
    bitboards::Bitboard,
    file::File,
    rank::Rank,
};

pub const BB_SQUARES: [Bitboard; 64] = init_bb_squares();

const fn init_bb_squares() -> [Bitboard; 64] {
    let mut bb_squares = [Bitboard::new(0); 64];
    let mut i = 0;

    while i < 64 {
        bb_squares[i] = Bitboard::new(1).shl(i as u64);
        i += 1;
    }

    bb_squares
}

const NAMES: [&str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Debug)]
pub enum Square {
    A1 = 0, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,
}

impl Square {
    pub const fn idx(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        NAMES[self as usize]
    }

    pub fn into_bitboard(self) -> Bitboard {
        Bitboard::new(1).shl(self.idx() as u64)
    }

    pub fn get_rank(self) -> Rank {
        Rank::from(self.idx() / 8)
    }

    pub fn get_file(self) -> File {
        File::from(self.idx() % 8)
    }
}

impl From<usize> for Square {
    #[rustfmt::skip]
    #[inline(always)]
    fn from(value: usize) -> Self {
        match value {
            0 => Square::A1, 1 => Square::B1, 2 => Square::C1, 3 => Square::D1,
            4 => Square::E1, 5 => Square::F1, 6 => Square::G1, 7 => Square::H1,
            8 => Square::A2, 9 => Square::B2, 10 => Square::C2, 11 => Square::D2,
            12 => Square::E2, 13 => Square::F2, 14 => Square::G2, 15 => Square::H2,
            16 => Square::A3, 17 => Square::B3, 18 => Square::C3, 19 => Square::D3,
            20 => Square::E3, 21 => Square::F3, 22 => Square::G3, 23 => Square::H3,
            24 => Square::A4, 25 => Square::B4, 26 => Square::C4, 27 => Square::D4,
            28 => Square::E4, 29 => Square::F4, 30 => Square::G4, 31 => Square::H4,
            32 => Square::A5, 33 => Square::B5, 34 => Square::C5, 35 => Square::D5,
            36 => Square::E5, 37 => Square::F5, 38 => Square::G5, 39 => Square::H5,
            40 => Square::A6, 41 => Square::B6, 42 => Square::C6, 43 => Square::D6,
            44 => Square::E6, 45 => Square::F6, 46 => Square::G6, 47 => Square::H6,
            48 => Square::A7, 49 => Square::B7, 50 => Square::C7, 51 => Square::D7,
            52 => Square::E7, 53 => Square::F7, 54 => Square::G7, 55 => Square::H7,
            56 => Square::A8, 57 => Square::B8, 58 => Square::C8, 59 => Square::D8,
            60 => Square::E8, 61 => Square::F8, 62 => Square::G8, 63 => Square::H8,
            _ => panic!("{}", ChessError::SquareIndex(value)),
        }
    }
}

impl From<u8> for Square {
    #[inline(always)]
    fn from(value: u8) -> Self {
        Square::from(value as usize)
    }
}
impl From<u16> for Square {
    #[inline(always)]
    fn from(value: u16) -> Self {
        Square::from(value as usize)
    }
}
impl From<u32> for Square {
    #[inline(always)]
    fn from(value: u32) -> Self {
        Square::from(value as usize)
    }
}
impl From<u64> for Square {
    #[inline(always)]
    fn from(value: u64) -> Self {
        Square::from(value as usize)
    }
} 
impl From<Bitboard> for Square {
    #[inline(always)]
    fn from(bb: Bitboard) -> Self {
        assert!(
            bb.count_ones() == 1,
            "{}", ChessError::InvalidSquareMask
        );
        Square::from(bb.trailing_zeros() as usize)
    }
}

impl Div<u8> for Square {
    type Output = u8;

    #[inline(always)]
    fn div(self, rhs: u8) -> Self::Output {
        (self as u8) / rhs
    }
}

impl Rem<u8> for Square {
    type Output = u8;

    #[inline(always)]
    fn rem(self, rhs: u8) -> Self::Output {
        (self as u8) % rhs
    }
}