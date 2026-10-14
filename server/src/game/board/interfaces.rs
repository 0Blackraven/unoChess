pub enum Pieces {
    King = 0,
    Queen = 1,
    Rook = 2,
    Bishop = 3,
    Knight = 4,
    Pawn = 5,
    None = 6
}

pub enum Sides {
    White = 0,
    Black = 1
}

pub struct GameState {
    active_side: Sides,
    castling_rights: Bitboard,
    en_passant: Option<Square>,
    zobrist_key: u64,
    halfmove_clock: u8,
    fullmove_number: u16,
    phase: i32,
    // eval_base: 
}



pub struct History {
    list: [GameState; 500], // 500 is the max number of moves in a chess game 
    count: usize,
}

pub struct ZobristHash {
     piece_keys: [[[u64; 64]; 6]; 2], // piece types = 6, sides = 2, squares = 64
     side_keys: [u64; 2], // sides = 2
     castling_keys: [u64; 16], // castling rights = 16
     en_passant_keys: [u64; 65], // en passant files = 8
}

impl ZobbristHash {
    pub fn piece(&self, side: Side, piece: Piece, square: Square) -> ZobristKey {
    self.rnd_pieces[side.idx()][piece.idx()][square.idx()]
    }

    // Get the random for the passed-in castling permission
    pub fn castling(&self, permissions: Bitboard) -> ZobristKey {
        self.rnd_castling[permissions.idx()]
    }

    // Get the Random for the side to move
    pub fn side(&self, side: Side) -> u64 {
        self.rnd_sides[side.idx()]
    }

    // Get the Random for the en-passant square that is passed in, or the one for the "65th" square if there is     none.
    pub fn en_passant(&self, en_passant: Option<Square>) -> ZobristKey {
        match en_passant {
            Some(ep) => self.rnd_en_passant[ep as usize],
            None => self.rnd_en_passant[NrOf::SQUARES],
        }
    }
}