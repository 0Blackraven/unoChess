use crate::chess::base::{
    piece::Pieces,
    square::Square,
};

// pub struct ChessMove {
//     pub piece : Pieces, 
//     pub from : Square,
//     pub to : Square,
//     pub castling : bool,
//     pub en_passant : bool,
//     pub is_double_step : bool,
//     pub captured_piece : Pieces

        // this should have been the best way but naaahh the next magic appears 
        // pieces are 6 so 3 bits
        // from and to are squares so are 63 so 6 bits
        // captured_piece is piece so 3 bits
        // enpassant double_step and castling are bools so 3 bits for all
        // promoted to takes 3 bits 
        // total = 24 bits 
        // from to piece captured_piece promoted_to enpassant double_step castling
        // 1 1 1 3 3 3 6 6
// }

const SQUARE_MASK: u32 = 0x3F;
const PIECE_MASK: u32 = 0x7;
const BIT_MASK: u32 = 0x1;


#[derive(Clone, Copy)]
pub struct ChessMove(u32);

impl ChessMove {
    pub fn encoded(self) -> u32 {
        self.0
    }

    pub fn get_piece(&self) -> Pieces {
        let index = (self.0 >> 12) & PIECE_MASK;
        Pieces::from(index as usize)
    }

    pub fn get_from(&self) -> Square {
        let index = (self.0 >> 6) & SQUARE_MASK;
        Square::from(index as usize)
    }

    pub fn get_to(&self) -> Square {
        let index = self.0 & SQUARE_MASK;
        Square::from(index as usize)
    }

    pub fn get_captured_piece(&self) -> Pieces {
        let index = (self.0 >> 15) & PIECE_MASK;
        Pieces::from(index as usize)
    }

    pub fn get_promotion(&self) -> Pieces {
        let index = (self.0 >> 18) & PIECE_MASK;
        Pieces::from(index as usize)
    }

    pub fn get_castling(&self) -> bool {
        ((self.0 >> 23) & BIT_MASK) != 0
    }

    pub fn if_double_stepped(&self) -> bool {
        ((self.0 >> 22) & BIT_MASK) != 0
    }

    pub fn is_en_passant(&self) -> bool {
        ((self.0 >> 21) & BIT_MASK) != 0
    }

    pub fn new(
        piece: Pieces,
        from: Square,
        to: Square,
        captured_piece: Pieces,
        promoted_to: Pieces,
        en_passant: bool,
        double_step: bool,
        castling: bool,
    ) -> Self {
        let mov =
            (to.idx() as u32)
            | ((from.idx() as u32) << 6)
            | ((piece.idx() as u32) << 12)
            | ((captured_piece.idx() as u32) << 15)
            | ((promoted_to.idx() as u32) << 18)
            | ((en_passant as u32) << 21)
            | ((double_step as u32) << 22)
            | ((castling as u32) << 23);

        Self(mov)
    }

    pub fn new_empty() -> Self {
        Self(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chess_move_round_trip() {
        let mov = ChessMove::new(
            Pieces::Knight,
            Square::from(12 as u32),
            Square::from(36 as u32),
            Pieces::Pawn,
            Pieces::Queen,
            true,
            false,
            true,
        );

        // Piece information
        assert_eq!(mov.get_piece().idx(), Pieces::Knight.idx());
        assert_eq!(mov.get_captured_piece().idx(), Pieces::Pawn.idx());
        assert_eq!(mov.get_promotion().idx(), Pieces::Queen.idx());

        // Square information
        assert_eq!(mov.get_from().idx(), 12);
        assert_eq!(mov.get_to().idx(), 36);

        // Special move flags
        assert!(mov.is_en_passant());
        assert!(!mov.if_double_stepped());
        assert!(mov.get_castling());
    }

    #[test]
    fn test_empty_pieces() {
        let mov = ChessMove::new(
            Pieces::Pawn,
            Square::from(0 as u32),
            Square::from(63 as u32),
            Pieces::None,
            Pieces::None,
            false,
            false,
            false,
        );

        assert_eq!(mov.get_captured_piece(), Pieces::None);
        assert_eq!(mov.get_promotion(), Pieces::None);
        assert!(!mov.is_en_passant());
        assert!(!mov.if_double_stepped());
        assert!(!mov.get_castling());
    }

    #[test]
    fn test_move_size() {
        assert_eq!(std::mem::size_of::<ChessMove>(), 4);
    }
}