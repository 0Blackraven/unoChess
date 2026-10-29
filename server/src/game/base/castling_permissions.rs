use crate::game::base::bitboards::Bitboard;

#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Debug)]
pub struct Permissions;
impl Permissions {
    pub const WK: Bitboard = Bitboard::new(1);
    pub const WQ: Bitboard = Bitboard::new(2);
    pub const BK: Bitboard = Bitboard::new(4);
    pub const BQ: Bitboard = Bitboard::new(8);
    pub const ALL: Bitboard = Bitboard::new(15);
}