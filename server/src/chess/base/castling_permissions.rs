use crate::chess::base::bitboards::Bitboard;

#[derive(Copy, Clone, PartialEq, Eq, Ord, PartialOrd, Debug)]
pub struct Permissions;
impl Permissions {
    const WK: Bitboard = Bitboard::new(1);
    const WQ: Bitboard = Bitboard::new(2);
    const BK: Bitboard = Bitboard::new(4);
    const BQ: Bitboard = Bitboard::new(8);
    const ALL: Bitboard = Bitboard::new(15);

    const WK_CASTLE_MASK: Bitboard = Bitboard::new(0x0000_0000_0000_0060);
    const WQ_CASTLE_MASK: Bitboard = Bitboard::new(0x0000_0000_0000_000E);
    const BK_CASTLE_MASK: Bitboard = Bitboard::new(0x6000_0000_0000_0000);
    const BQ_CASTLE_MASK: Bitboard = Bitboard::new(0x0E00_0000_0000_0000);

    pub fn check_occupancy_for_castle(coccupied_bitboard: Bitboard, castle_type: CastleType) -> bool {
        match castle_type {
            CastleType::WK => (coccupied_bitboard & Self::WK_CASTLE_MASK).is_empty(),
            CastleType::WQ => (coccupied_bitboard & Self::WQ_CASTLE_MASK).is_empty(),
            CastleType::BK => (coccupied_bitboard & Self::BK_CASTLE_MASK).is_empty(),
            CastleType::BQ => (coccupied_bitboard & Self::BQ_CASTLE_MASK).is_empty(),
            
        }
    }

    pub const fn get_all_permissions() -> Bitboard {
        Self::ALL
    }

    pub const fn  get_indivisual_permission(castle_type: &CastleType) -> Bitboard {
        match *castle_type {
            CastleType::WK => Self::WK,
            CastleType::WQ => Self::WQ,
            CastleType::BK => Self::BK,
            CastleType::BQ => Self::BQ,
        }
    }
}

pub enum CastleType {
    WK,
    WQ,
    BK,
    BQ
}