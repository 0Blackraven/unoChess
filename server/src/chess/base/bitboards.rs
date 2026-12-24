use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr, Sub};

use crate::chess::base::square::Square;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
pub struct Bitboard(u64);

impl Bitboard {
    pub const fn empty () -> Self {
        Bitboard(0)
    }

    pub const fn new (value: u64) -> Self {
        Bitboard(value)
    }

    pub const fn count_ones(&self) -> u32 {
        self.0.count_ones()
    }

    pub fn trailing_zeros(self) -> u32 {
        self.0.trailing_zeros()
    }

    pub const fn shl(self, rhs: u64) -> Self {
        Self(self.0 << rhs)
    }

    pub const fn shr(self, rhs: u64) -> Self {
        Self(self.0 >> rhs)
    }

    pub fn idx(self) -> usize {
        self.0 as usize
    }

    pub const fn as_u64(self)-> u64 {
        self.0
    }

    pub fn reverse_bits(self) -> Self {
        Bitboard(self.0.reverse_bits())
    }

    pub fn is_empty(&self) -> bool {
        *self == Bitboard::empty()
    }
    
    pub fn pop_LSB_from_bitboard(&mut self) -> Option<usize>{
        if self.is_empty() {
            return None;
        }

        let index = self.trailing_zeros() as usize;
        self.0 &= self.0 - 1;

        return Some(index);
    }
}

impl BitAnd for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn bitand(self, rhs:Self) -> Self {
        Bitboard(self.0 & rhs.0)
    }
}

impl BitOr for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn bitor(self, rhs:Self) -> Self {
        Bitboard(self.0 | rhs.0)
    }
}

impl BitXor for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn bitxor(self, rhs:Self) -> Self {
        Bitboard(self.0 ^ rhs.0)
    }
}

impl Not for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn not(self) -> Self {
        Bitboard(!self.0)
    }
}

impl BitAndAssign for Bitboard {
    #[inline(always)]
    fn bitand_assign(&mut self , rhs: Self) {
        self.0 &= rhs.0
    }
}

impl BitOrAssign for Bitboard {
    #[inline(always)]
    fn bitor_assign(&mut self , rhs: Self) {
        self.0 |= rhs.0
    }
}

impl BitXorAssign for Bitboard {
    #[inline(always)]
    fn bitxor_assign(&mut self , rhs: Self) {
        self.0 ^= rhs.0
    }
}

impl Shl<u64> for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn shl(self, rhs: u64) -> Self::Output {
        Bitboard(self.0 << rhs)
    }
}

impl Shr<u64> for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn shr(self, rhs: u64) -> Self::Output {
        Bitboard(self.0 >> rhs)
    }
}

impl Sub<Bitboard> for Bitboard {
    type Output = Self;

    #[inline(always)]
    fn sub(self, rhs: Bitboard) -> Self::Output {
        Bitboard(self.0.wrapping_sub(rhs.0))
    }
}