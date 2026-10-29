use std::ops::RangeInclusive;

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

impl File {
    #[inline(always)]
    pub fn range() -> RangeInclusive<u8> {
        RANGE
    }

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }
}

const RANGE: RangeInclusive<u8> = (File::A as u8)..=(File::H as u8);