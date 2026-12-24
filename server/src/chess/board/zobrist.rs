use rand::{RngExt, SeedableRng};
use rand_chacha::ChaChaRng;

use crate::chess::base::{
    bitboards::Bitboard,
    piece::Pieces,
    side::Sides,
    square::Square,
};

type ZobristKey = u64;

const RNG_SEED: [u8; 32] = [125; 32];

#[derive(Clone, Copy)]
pub struct ZobristHash {
     piece_keys: [[[ZobristKey; 64]; 6]; 2], // piece types = 6, sides = 2, squares = 64
     side_keys: [ZobristKey; 2], // sides = 2
     castling_keys: [ZobristKey; 16], // castling rights = 16
     en_passant_keys: [ZobristKey; 65], // en passant files = 8
}

impl ZobristHash {
    pub fn piece(&self, side: Sides, piece: Pieces, square: Square) -> ZobristKey {
    self.piece_keys[side.idx()][piece.idx()][square.idx()]
    }

    // Get the random for the passed-in castling permission
    pub fn castling(&self, permissions: Bitboard) -> ZobristKey {
        self.castling_keys[permissions.idx()]
    }

    // Get the Random for the side to move
    pub fn side(&self, side: Sides) -> u64 {
        self.side_keys[side.idx()]
    }

    // Get the Random for the en-passant square that is passed in, or the one for the "65th" square if there is none.
    pub fn en_passant(&self, en_passant: Option<Square>) -> ZobristKey {
        match en_passant {
            Some(ep) => self.en_passant_keys[ep as usize],
            None => self.en_passant_keys[64],
        }
    }

    pub fn new() -> Self {
        let mut random = ChaChaRng::from_seed(RNG_SEED);
        let mut zobrist_hash = Self {
            piece_keys : [[[0;64];6];2],
            side_keys : [0; 2],
            castling_keys : [0; 16],
            en_passant_keys : [0; 65]
        };

        zobrist_hash.piece_keys.iter_mut().for_each(|side| {
            side.iter_mut().for_each(|piece| {
                piece
                    .iter_mut()
                    .for_each(|square| *square = random.random::<u64>())
            })
        });

        zobrist_hash
            .castling_keys
            .iter_mut()
            .for_each(|permission| *permission = random.random::<u64>());

        zobrist_hash
            .side_keys
            .iter_mut()
            .for_each(|side| *side = random.random::<u64>());

        zobrist_hash
            .en_passant_keys
            .iter_mut()
            .for_each(|ep| *ep = random.random::<u64>());

        zobrist_hash
    }

}