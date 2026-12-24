use crate::chess::{
    base::{
        bitboards::Bitboard,
        castling_permissions::{CastleType, Permissions},
        piece::Pieces,
        side::Sides,
        square::{BB_SQUARES, Square},
    },
    board::board::Board,
};

fn create_piece_fen(board: &Board) -> String {
    let mut piece_fen = String::new();

    for rank in (0u8..8).rev() {
        let mut empty_count = 0;

        for file in 0u8..8 {
            let square = Square::from(rank*8 + file);
            let piece = board.piece_list[square as usize];

            if piece == Pieces::None {
                empty_count+= 1;
                continue;
            }

            if empty_count != 0 {
                piece_fen.push_str(&empty_count.to_string());
                empty_count = 0;
            }

            let is_white = (board.white_pieces() & BB_SQUARES[square as usize]) != Bitboard::new(0);

            let piece_char = piece.piece_as_fen(is_white);

            piece_char.inspect(|c| piece_fen.push(*c));
        }

        if empty_count != 0 {
            piece_fen.push_str(&empty_count.to_string());
        }

        if rank != 0 {
            piece_fen.push('/');
        }
    }

    piece_fen
}

fn create_side_fen(board: &Board) -> String {
    match board.game_state.active_side {
        Sides::Black => "b".to_string(),
        Sides::White => "w".to_string()
    }
}

fn create_castling_fen(board: &Board) -> String {
    let mut castling_fen = String::new();

    const RULES_LIST: [(Bitboard, char); 4] = [
        (Permissions::get_indivisual_permission(&CastleType::WK), 'K'),
        (Permissions::get_indivisual_permission(&CastleType::WQ), 'Q'),
        (Permissions::get_indivisual_permission(&CastleType::BK), 'k'),
        (Permissions::get_indivisual_permission(&CastleType::BQ), 'q')
    ];

    let castling_rights = board.game_state.castling_rights;

    for (persmission, ch) in RULES_LIST {
        if castling_rights & persmission != Bitboard::empty() {
            castling_fen.push(ch);
        }
    }

    if castling_fen.is_empty() {
        castling_fen.push('-');
    }

    castling_fen
}

fn create_en_passant_fen(board: &Board) -> String {
    match board.game_state.en_passant() {
        Some(sq) => sq.name().to_string(),
        None => "-".to_string()
    }
}

fn create_half_clock_fen(board: &Board) -> String {
    format!("{}", board.game_state.halfmove_clock)
}

fn create_fullmove_fen(board: &Board) -> String {
    format!("{}", board.game_state.fullmove_number)
}

impl  Board {
    pub fn create_fen(&self) -> String {
        let piece_fen = create_piece_fen(self);
        let side_fen = create_side_fen(self);
        let castling_fen = create_castling_fen(self);
        let en_passant_fen = create_en_passant_fen(self);
        let halfmove_fen = create_half_clock_fen(self);
        let fullmove_fen = create_fullmove_fen(self);

        [piece_fen, side_fen, castling_fen, en_passant_fen, halfmove_fen, fullmove_fen].join(" ")
    }
}
