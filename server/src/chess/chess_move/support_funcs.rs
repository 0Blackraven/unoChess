use crate::chess::{
    base::{
        bitboards::Bitboard,
        piece::Pieces,
        side::Sides,
        square::{BB_SQUARES, Square},
    },
    board::board::Board,
};

impl Board {
    pub fn remove_piece(&mut self, side:Sides, square:Square, piece:Pieces) {
        self.pieces_bitboards[side as usize][piece as usize] ^= BB_SQUARES[square.idx()];
        self.sides_bitboards[side as usize] ^= BB_SQUARES[square.idx()];
        self.piece_list[square as usize] = Pieces::None;
        self.game_state.zobrist_key ^= self.zobrist_hash.piece(side, piece, square);

        // eval handle later
    }

    pub fn put_piece(&mut self, piece: Pieces, side: Sides, square: Square) {
        self.pieces_bitboards[side as usize][piece as usize] |=  BB_SQUARES[square.idx()];
        self.sides_bitboards[side as usize] |= BB_SQUARES[square.idx()];
        self.piece_list[square as usize] = piece;
        self.game_state.zobrist_key ^= self.zobrist_hash.piece(side, piece, square);

        // eval handle later
    }

    pub fn move_piece(&mut self, piece: Pieces, side: Sides, from: Square, to: Square) {
        self.remove_piece(side, from, piece);
        self.put_piece(piece, side, to);
    }

    pub fn set_en_passant_square(&mut self, square: Square) {
        self.game_state.zobrist_key ^= self.zobrist_hash.en_passant(self.game_state.en_passant());
        self.game_state.set_en_passant_square(square);
        self.game_state.zobrist_key ^= self.zobrist_hash.en_passant(self.game_state.en_passant());
    }

    pub fn clear_en_passant_square(&mut self) {
        self.game_state.zobrist_key ^= self.zobrist_hash.en_passant(self.game_state.en_passant());
        self.game_state.reset_en_passant_sqaure();
        self.game_state.zobrist_key ^= self.zobrist_hash.en_passant(self.game_state.en_passant());
    }

    pub fn change_side(&mut self) {
        self.game_state.zobrist_key ^= self.zobrist_hash.side(self.game_state.active_side);
        self.game_state.active_side.swap_side();
        self.game_state.zobrist_key ^= self.zobrist_hash.side(self.game_state.active_side);
    }

    pub fn update_castling(&mut self, new_permissions: Bitboard) {
        self.game_state.zobrist_key ^= self.zobrist_hash.castling(self.game_state.castling_rights);
        self.game_state.castling_rights = new_permissions;
        self.game_state.zobrist_key ^= self.zobrist_hash.castling(self.game_state.castling_rights);
    }
}