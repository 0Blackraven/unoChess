pub type Bitboard = u64;

impl Bitboard {
    pub const fn empty () -> Self {
        Bitboard(0)
    }

    pub const fn new () -> Self {
        Bitboard(0)
    }

    pub const fn count_ones(&self) -> u32 {
        self.0.count_ones()
    }
}