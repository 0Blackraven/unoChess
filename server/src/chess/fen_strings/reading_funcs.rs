use std::ops::RangeInclusive;

use anyhow::Error;

use crate::{
    chess::{
        base::{
            castling_permissions::{CastleType, Permissions},
            file::File,
            piece::Pieces,
            rank::Rank,
            side::Sides,
            square::{BB_SQUARES, Square},
        },
        board::{board::Board, gamestate::{FULLMOVE_LIMIT, HALFMOVE_LIMIT}},
        util::algebraic_square_to_number,
    },
    error::FenError,
};


const CORRECT_FEN_PARTS: usize = 6;
const INCOMPLETE_LENGTH: usize = 4;

const SPLITTER: char = '/';
const DASH: char = '-';
const EM_DASH: char = '–';
const SPACE: char = ' ';
const EP_SQUARES_WHITE: RangeInclusive<Square> = Square::A3..=Square::H3;
const EP_SQUARES_BLACK: RangeInclusive<Square> = Square::A6..=Square::H6;
const INITIAL_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn split_fen_parts (fen_string: Option<&str>) -> Result<Vec<String>, Error> {
    let string = match fen_string {
        Some(x) => x,
        None => INITIAL_FEN
    };

    let mut fen_parts: Vec<String> = string
        .replace(EM_DASH, DASH.encode_utf8(&mut [0;4]))
        .split(SPACE)
        .map(String::from)
        .collect();

    if fen_parts.len() == INCOMPLETE_LENGTH {
        fen_parts.append(&mut vec![String::from("0"), String::from("1")]);
    }

    if fen_parts.len() != CORRECT_FEN_PARTS {
        return Err(FenError::IncorrectLength.into());
    }

    Ok(fen_parts)
}

fn setup_pieces (board: &mut Board, piece_fen: &str) -> Result<(), Error>{
    let mut rank = Rank::R8 as u8;
    let mut file = File::A as u8;

    for c in piece_fen.chars() {
        let square = ((rank * 8) + file) as usize;

        match c {
            'k' => board.pieces_bitboards[Sides::Black as usize][Pieces::King as usize] |= BB_SQUARES[square],
            'K' => board.pieces_bitboards[Sides::White as usize][Pieces::King as usize] |= BB_SQUARES[square],
            'q' => board.pieces_bitboards[Sides::Black as usize][Pieces::Queen as usize] |= BB_SQUARES[square],
            'Q' => board.pieces_bitboards[Sides::White as usize][Pieces::Queen as usize] |= BB_SQUARES[square],
            'b' => board.pieces_bitboards[Sides::Black as usize][Pieces::Bishop as usize] |= BB_SQUARES[square],
            'B' => board.pieces_bitboards[Sides::White as usize][Pieces::Bishop as usize] |= BB_SQUARES[square],
            'r' => board.pieces_bitboards[Sides::Black as usize][Pieces::Rook as usize] |= BB_SQUARES[square],
            'R' => board.pieces_bitboards[Sides::White as usize][Pieces::Rook as usize] |= BB_SQUARES[square],
            'n' => board.pieces_bitboards[Sides::Black as usize][Pieces::Knight as usize] |= BB_SQUARES[square],
            'N' => board.pieces_bitboards[Sides::White as usize][Pieces::Knight as usize] |= BB_SQUARES[square],
            'p' => board.pieces_bitboards[Sides::Black as usize][Pieces::Pawn as usize] |= BB_SQUARES[square],
            'P' => board.pieces_bitboards[Sides::White as usize][Pieces::Pawn as usize] |= BB_SQUARES[square],
            '1'..='8' => {
                if let Some(s) = c.to_digit(10){
                    file += s as u8;
                }
            }
            SPLITTER => {
                if file != 8 {
                    return Err(FenError::Part1.into());
                }
                rank -= 1;
                file = 0;
            }
            _ => return Err(FenError::Part1.into()),
        };

        if "kqrbnpKQRBNP".contains(c) {
            file += 1;
        }
    }

    Ok(())
}

fn setup_side (board: &mut Board, side_fen: &str) -> Result<(), Error> {
    if side_fen.len() != 1 {
        return Err(FenError::Part2.into());
    }
    if let Some(s) = side_fen.chars().next() {
        match s {
            'w' => board.game_state.active_side = Sides::White,
            'b' => board.game_state.active_side = Sides::Black,
            _ => return Err(FenError::Part2.into())
        }
        return Ok(())
    }

    Err(FenError::Part2.into())
}

fn setup_castling(board: &mut Board, castling_fen: &str) -> Result<(), Error> {
    if !(1..=4).contains(&castling_fen.len()) {
        return Err(FenError::Part3.into());
    }

    for c in castling_fen.chars() {
        match c {
            'K' => board.game_state.castling_rights |= Permissions::get_indivisual_permission(&CastleType::WK),
            'Q' => board.game_state.castling_rights |= Permissions::get_indivisual_permission(&CastleType::WQ),
            'k' => board.game_state.castling_rights |= Permissions::get_indivisual_permission(&CastleType::BK),
            'q' => board.game_state.castling_rights |= Permissions::get_indivisual_permission(&CastleType::BQ),
            '-' => (),
            _ => return Err(FenError::Part3.into()),
        }
    }

    Ok(())
}

fn setup_enpassant (board: &mut Board, enpassant_fen: &str) -> Result<(), Error> {
    if  enpassant_fen.len() == 1
        && let Some(x) = enpassant_fen.chars().next()
        && x == DASH
    {
        return Ok(());
    }

    if enpassant_fen.len() == 2 {
        let number = algebraic_square_to_number(enpassant_fen);

        match number {
            Some(n)
                if EP_SQUARES_WHITE.contains(&Square::from(n))
                    || EP_SQUARES_BLACK.contains(&Square::from(n)) =>
            {
                board.game_state.set_en_passant_square(Square::from(n));
                return Ok(());
            }
            _ => return Err(FenError::Part4.into()),
        };
    }

    Err(FenError::Part4.into())
}

fn setup_half_move_clock(board: &mut Board, part: &str) -> Result<(), Error> {
    if (1..=3).contains(&part.len())
        && let Ok(x) = part.parse::<u8>()
        && x <= HALFMOVE_LIMIT
    {
        board.game_state.halfmove_clock = x;
        return Ok(());
    }

    Err(FenError::Part5.into())
}

fn setup_full_move_number(board: &mut Board, part: &str) -> Result<(), Error> {
    if !part.is_empty()
        && part.len() <= 4
        && let Ok(x) = part.parse::<u16>()
        && x <= FULLMOVE_LIMIT
    {
        board.game_state.fullmove_number = x;
        return Ok(());
    }

    Err(FenError::Part6.into())
}

impl Board {
    pub fn fen_setup(&mut self, fen_string: Option<&str>) -> Result<(), Error>{
        let fen_parts = split_fen_parts(fen_string)?;
        
        let mut temp_board = self.clone();
        temp_board.reset();

        setup_pieces(&mut temp_board, &fen_parts[0])?;
        setup_side(&mut temp_board, &fen_parts[1])?;
        setup_castling(&mut temp_board, &fen_parts[2])?;
        setup_enpassant(&mut temp_board, &fen_parts[3])?;
        setup_half_move_clock(&mut temp_board, &fen_parts[4])?;
        setup_full_move_number(&mut temp_board, &fen_parts[5])?;

        temp_board.init();
        *self = temp_board;

        Ok(())
    }
}
