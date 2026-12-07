use crate::game::{base::{bitboards::Bitboard, castling_permissions::Permissions, piece::Pieces, side::Sides, square::{BB_SQUARES, Square}}, board::board::Board, chess_move::def::ChessMove, move_generation::move_generator::MoveGenerator};

type PermissionsPerSquare = [u64; 64];

const fn permissions_per_square() -> PermissionsPerSquare {
    let mut cp: PermissionsPerSquare = [Permissions::ALL.as_u64(); 64];

    cp[Square::A1.idx()] &= !Permissions::WQ.as_u64();
    cp[Square::E1.idx()] &= !Permissions::WK.as_u64() & !Permissions::WQ.as_u64();
    cp[Square::H1.idx()] &= !Permissions::WK.as_u64();
    cp[Square::A8.idx()] &= !Permissions::BQ.as_u64();
    cp[Square::E8.idx()] &= !Permissions::BK.as_u64() & !Permissions::BQ.as_u64();
    cp[Square::H8.idx()] &= !Permissions::BK.as_u64();

    cp
}

const PERM_PER_SQUARE: PermissionsPerSquare = permissions_per_square();


impl Board {

    // cant use move without writing it as r#move so make peace with move being mov
    pub fn make(&mut self, mov: ChessMove, mg: &MoveGenerator) -> bool {
        let mut current_game_state = self.game_state;
        current_game_state.next_move = mov;
        self.history.push_gameState(current_game_state);
        let current_side = self.myself();
        let opponent = self.opponent();

        let piece: Pieces = mov.get_piece();
        let from = mov.get_from();
        let to = mov.get_to();
        let captured_piece: Pieces = mov.get_captured_piece();
        let promoted_to: Pieces = mov.get_promotion();
        let castling = mov.get_castling();
        let is_double_step = mov.if_double_stepped();
        let is_en_passant = mov.is_en_passant();

        let has_castle_perm = self.game_state.castling_rights > Bitboard::empty();

        self.game_state.increment_halfmove();

        if self.game_state.is_en_passant_some() {
            self.game_state.reset_en_passant_sqaure();
        }

        if !captured_piece.is_empty() {
            self.remove_piece(current_side, to, captured_piece);
            self.game_state.reset_halfmove_clock();

            if captured_piece.is_rook() {
                let new_permission = self.game_state.castling_rights & Bitboard::new(PERM_PER_SQUARE[to as usize]);
                self.update_castling(new_permission);
            }
        }

        if !captured_piece.is_pawn() {
            self.move_piece(piece, current_side, from, to);
        }else {
            self.remove_piece(current_side, from, piece);
            if promoted_to.is_empty(){
                self.put_piece(piece, current_side, to);
            }else {
                self.put_piece(promoted_to, current_side, to);
            }
            self.game_state.reset_halfmove_clock();

            if is_en_passant {
                self.remove_piece(opponent, Square::from(to as u8 ^ 8), Pieces::Pawn);//my ass would have never figured this out lol So what happens is enpassant sqaures are on 3 for black and 6 for white so say black does enpassant so i will need to remove pawn from 4 and vice versa beauty of this xor is that it subtracts 8 from 40  41  42  43  44  45  46  47 (rank 6) and adds 8 to 16  17  18  19  20  21  22  23 (rank 3) rest figure out urself i said too much thank u 
            }

            if is_double_step {
                self.game_state.set_en_passant_square(Square::from(to as u8 ^ 8));
            }
        }

        if captured_piece.is_king() || captured_piece.is_rook() {
            let new_permission = self.game_state.castling_rights & Bitboard::new(PERM_PER_SQUARE[from as usize]);
            self.update_castling(new_permission);
        }

        if castling {
            match to {
                Square::G1 => self.move_piece( Pieces::Rook, current_side, Square::H1, Square::F1),
                Square::C1 => self.move_piece(Pieces::Rook, current_side, Square::A1, Square::D1),
                Square::G8 => self.move_piece(Pieces::Rook, current_side, Square::H8, Square::F8),
                Square::C8 => self.move_piece(Pieces::Rook, current_side, Square::A8, Square::D8),
                _ => panic!("Error moving rook during castling."),
            }
        }

        self.swap_side();

        if current_side == Sides::Black {
            self.game_state.fullmove_number += 1;
        }

        let is_move_legal:bool = !mg.is_square_attacked(self, opponent, self.king_square(current_side));
        if !is_move_legal {
        self.unmake();
        }

        is_move_legal
    }

    fn unmake(&mut self) {
        if let Some(previous_game_state) = self.history.pop_gameState() {
            self.game_state = previous_game_state;
        }else {
            return;
        }

        let current_side = self.myself();
        let opponent = self.opponent();
        let last_move = self.game_state.next_move;

        let piece = last_move.get_piece();
        let from = last_move.get_from();
        let to = last_move.get_to();
        let captured_piece: Pieces = last_move.get_captured_piece();
        let promoted_to: Pieces = last_move.get_promotion();
        let castling = last_move.get_castling();
        let is_en_passant = last_move.is_en_passant();

        if promoted_to.is_empty() {
            remove_piece(self, current_side, promoted_to, to);
            put_piece(self, current_side, Pieces::Pawn, from);
        }else {
            reverse_move(self, current_side, piece, to, from);
        }

        if castling {
            match to {
                Square::G1 => reverse_move(self, current_side, Pieces::Rook, Square::F1, Square::H1),
                Square::C1 => reverse_move(self, current_side, Pieces::Rook, Square::D1, Square::A1),
                Square::G8 => reverse_move(self, current_side, Pieces::Rook, Square::F8, Square::H8),
                Square::C8 => reverse_move(self, current_side, Pieces::Rook, Square::D8, Square::A8),
                _ => panic!("Error: Reversing castling rook move."),
            };
        }

        if !captured_piece.is_empty(){
            put_piece(self, opponent, captured_piece, to);
        }

        if is_en_passant {
            put_piece(self, opponent, Pieces::Pawn, Square::from(to as u8 ^ 8));
        }
    }
}

fn remove_piece(board: &mut Board, side: Sides, piece: Pieces, square: Square) {
    board.pieces_bitboards[side as usize][piece as usize] ^= BB_SQUARES[square.idx()];
    board.sides_bitboards[side as usize] ^= BB_SQUARES[square.idx()];
    board.piece_list[square as usize] = Pieces::None;
}

fn put_piece(board: &mut Board, side: Sides, piece: Pieces, square: Square) {
    board.pieces_bitboards[side as usize][piece as usize] |= BB_SQUARES[square.idx()];
    board.sides_bitboards[side as usize] |= BB_SQUARES[square.idx()];
    board.piece_list[square as usize] = piece;
}

fn reverse_move(board: &mut Board, side: Sides, piece: Pieces, remove: Square, put: Square) {
    remove_piece(board, side, piece, remove);
    put_piece(board, side, piece, put);
}