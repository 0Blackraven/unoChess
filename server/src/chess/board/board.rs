use crate::chess::base::bitboards::Bitboard;
use crate::chess::base::piece::Pieces;
use crate::chess::base::side::Sides;
use crate::chess::board::gamestate::GameState;
use crate::chess::board::history::History;
use crate::chess::board::zobrist::ZobristHash;
use crate::chess::util::next;
use std::sync::Arc;

#[derive(Clone)]
pub struct Board {
    pub pieces_bitboards: [[Bitboard; 6]; 2], // piecestypes = 6 and sides = 2 
    pub sides_bitboards: [Bitboard; 2], // sides = 2
    pub piece_list: [Pieces; 64], // squares = 64
    pub game_state: GameState,
    pub history: History,
    pub zobrist_hash: Arc<ZobristHash>,
}

impl Board {
    pub fn new() -> Self {
        Self {
            pieces_bitboards: [[Bitboard::new(0); 6]; 2],
            sides_bitboards: [Bitboard::new(0); 2],
            piece_list: Pieces::new_list(),
            game_state: GameState::new(),
            history: History::new(),
            zobrist_hash: Arc::new(ZobristHash::new())
        }
    }

    pub fn init(&mut self) {
        let pieces_per_side_bitboards = self.init_pieces_per_side_bitboards();
        self.sides_bitboards[Sides::White as usize] = pieces_per_side_bitboards.0;
        self.sides_bitboards[Sides::Black as usize] = pieces_per_side_bitboards.1;

        self.piece_list = self.init_piece_list();
        self.game_state.zobrist_key = self.init_zobrist_key();
        // self.game_state.phase = self.init_phase();
        
    }

    pub fn init_pieces_per_side_bitboards(&self) ->(Bitboard, Bitboard) {
        let mut white_bitboard = Bitboard::empty();
        let mut black_bitboard = Bitboard::empty();

        for (piece_bitboard_black , piece_bitboard_white) in self.pieces_bitboards[Sides::Black as usize]
            .iter()
            .zip(self.pieces_bitboards[Sides::White as usize].iter()){
                black_bitboard = black_bitboard | *piece_bitboard_black;
                white_bitboard = white_bitboard | *piece_bitboard_white;
        }

        (white_bitboard, black_bitboard)
    }

    pub fn init_piece_list(&self) -> [Pieces; 64] {
        let mut piece_list = [Pieces::None; 64];
        let white_piece_bitboards = self.pieces_bitboards[Sides::White as usize];
        let black_piece_bitboards = self.pieces_bitboards[Sides::Black as usize];

        for (piece_type, (white_piece, black_piece)) in white_piece_bitboards
            .iter()
            .zip(black_piece_bitboards.iter())
            .enumerate() {
                let mut white = *white_piece;
                let mut black = *black_piece;
                
                while white > Bitboard::empty() {
                    let square = next(&mut white);
                    piece_list[square as usize] = Pieces::from(piece_type as usize);
                }

                while black > Bitboard::empty() {
                    let square = next(&mut black);
                    piece_list[square as usize] = Pieces::from(piece_type as usize);
                }
        }

        piece_list
    }

    pub fn init_zobrist_key(&self) -> u64 {
        let mut key : u64 = 0;
        let whites = self.pieces_bitboards[Sides::White as usize];
        let blacks = self.pieces_bitboards[Sides::Black as usize];

        for(piece_type, (white_pieces, black_pieces)) in whites.iter().zip(blacks.iter()).enumerate() {
            let mut w = *white_pieces;
            let mut b = *black_pieces;

            while w > Bitboard::empty() {
                let square = next(&mut w);
                key = key ^ self.zobrist_hash.piece(Sides::White, Pieces::from(piece_type), square)
            }

            while b > Bitboard::empty() {
                let square = next(&mut b);
                key = key ^ self.zobrist_hash.piece(Sides::Black, Pieces::from(piece_type), square)
            }
        }

        key = key ^ self.zobrist_hash.castling(self.game_state.castling_rights);
        key = key ^ self.zobrist_hash.side(self.game_state.active_side);
        key = key ^ self.zobrist_hash.en_passant(self.game_state.en_passant());

        key
    }
}