pub struct Board {
    pieces_bitboards: [[Bitboard; 6]; 2], // piecestypes = 6 and sides = 2 
    sides_bitboards: [Bitboard; 2], // sides = 2
    piece_list: [Piece; 64], // squares = 64
    game_state: GameState,
    history: History,
    zobrist_hash: Arc<ZobristHash>
}

impl Board {
    pub fn new() -> Self {
        Self {
            pieces_bitboards: [[Bitboard::new(); 6]; 2],
            sides_bitboards: [Bitboard::new(); 2],
            piece_list: Piece::new(),
            game_state: GameState::new(),
            history: History::new(),
            zobrist_hash: Arc::new(ZobristHash::new())
        }
    }

    pub fn init(&mut self) {
        let pieces_per_side_bitboards = self.init_pieces_per_side_bitboards();
        self.sides_bitboards[Sides::White] = pieces_per_side_bitboards.0;
        self.sides_bitboards[Sides::Black] = pieces_per_side_bitboards.1;

        self.piece_list = self.init_piece_list();
        self.game_state.zobrist_key = self.init_zobrist_key();
        // self.game_state.phase = self.init_phase();
        
    }

    pub fn init_pieces_per_side_bitboards(&self) ->(Bitboard, Bitboard) {
        let white_bitboard = Bitboard::empty();
        let black_bitboard = Bitboard::empty();

        for (piece_bitboard_black , piece_bitboard_white) in self.pieces_bitboards[Sides::Black as usize]
            .iter()
            .zip(self.pieces_bitboards[Sides::White as usize].iter()){
                black_bitboard = black_bitboard | *piece_bitboard_black;
                white_bitboard = white_bitboard | *piece_bitboard_white;
        }

        (white_bitboard, black_bitboard)
    }

    pub fn init_piece_list(&self) -> [Piece; 64] {
        let mut piece_list = [Piece::None; 64];
        let white_piece_bitboards = self.pieces_bitboards[Sides::White as usize];
        let black_piece_bitboards = self.pieces_bitboards[Sides::Black as usize];

        for (piece_type, (white_piece, black_piece)) in white_piece_bitboards
            .iter()
            .zip(black_piece_bitboards.iter())
            .enumerate() {
                let mut white = *white_piece;
                let mut black = *black_piece;
                
                while white > Bitboard::empty() {
                    let square = bits::next(&mut white);
                    piece_list[square as usize] = Piece::from(piece_type as u8);
                }

                while black > Bitboard::empty() {
                    let square = bits::next(&mut black);
                    piece_list[square as usize] = Piece::from(piece_type as u8);
                }
        }

        piece_list
    }

    pub fn init_zobrist_key(&self) -> u64 {
        let mut key : u64 = 0;
        let whhites = self.pieces_bitboards[Sides::White as usize];
        let blacks = self.pieces_bitboards[Sides::Black as usize];

        for(piece_type, (white_pieces, black_pieces)) in whites.iter().zip(blacks.iter()).enumerate() {
            let mut w = *white_pieces;
            let mut b = *black_pieces;

            while w > Bitboard::empty() {
                let square = bits::next(&mut w);
                key = key ^ self.zobrist_randoms.piece(Side::White, Piece::from(piece_type), square)
            }

            while b > Bitboard::empty() {
                let square = bits::next(&mut b);
                key = key ^ self.zobrist_randoms.piece(Side::Black, Piece::from(piece_type), square)
            }
        }

        key = key ^ self.zobrist_randoms.castling(self.game_state.castling_rights);
        key = key ^ self.zobrist_randoms.side(self.game_state.active_color);
        key = key ^ self.zobrist_randoms.en_passant(self.game_state.en_passant);
    }
}