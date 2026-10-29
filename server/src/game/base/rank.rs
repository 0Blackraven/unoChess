use std::ops::RangeInclusive;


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

impl Rank {
    #[inline(always)]
    pub fn range() -> RangeInclusive<u8>{
        RANGE
    }

    #[inline(always)]
    pub fn idx(self) -> usize {
        self as usize
    }
}

const RANGE: RangeInclusive<u8> = (Rank::R1 as u8)..=(Rank::R8 as u8);