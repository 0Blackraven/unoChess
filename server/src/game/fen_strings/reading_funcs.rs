
const correct_fen_parts: usize = 6;
const incomplete_length: usize = 4;

const SPLITTER: char = '/';
const DASH: char = '-';
const EM_DASH: char = '–';
const SPACE: char = ' ';
const EP_SQUARES_WHITE: RangeInclusive<Square> = Square::A3..=Square::H3;
const EP_SQUARES_BLACK: RangeInclusive<Square> = Square::A6..=Square::H6;

fn split_fen_parts (fen_string: Option<&str>) {
    let string = match fen_string {
        Some(x) => x,
        None => INITIAL_FEN
    };

    let fen_parts = string
        .replace(EM_DASH, DASH.encode_utf8(&mut [0;4]))
        .split(SPACE)
        .map(String::from)
        .collect();

    if(fen_parts.len() == incomplete_length){
        fen_parts.append(&mut vec![String::from("0"), String::from("1")]);
    }

    if(fen_parts.len() != correct_fen_parts){
        return Error(FenError::IncorrectLength);
    }

    Ok(fen_parts)
}

fn parse_pieces_from_fen (board: &mut Board, piece_fen: &str) {
    let mut rank = Rank::R8 as u8;
    let mut file = File::A as u8;

    for c in piece_fen.chars() {
        let square = ((rank * 8) + file) as usize;

        match c {
            'k' => board.pieces_bitboards[Sides::Black as usize][Pieces::King as usize] |= BB_SQUARE[square],
            'K' => board.pieces_bitboards[Sides::White as usize][Pieces::King as usize] |= BB_SQUARE[square],
            'q' => board.pieces_bitboards[Sides::Black as usize][Pieces::Queen as usize] |= BB_SQUARE[square],
            'Q' => board.pieces_bitboards[Sides::White as usize][Pieces::Queen as usize] |= BB_SQUARE[square],
            'b' => board.pieces_bitboards[Sides::Black as usize][Pieces::Bishop as usize] |= BB_SQUARE[square],
            'B' => board.pieces_bitboards[Sides::White as usize][Pieces::Bishop as usize] |= BB_SQUARE[square],
            'r' => board.pieces_bitboards[Sides::Black as usize][Pieces::Rook as usize] |= BB_SQUARE[square],
            'R' => board.pieces_bitboards[Sides::White as usize][Pieces::Rook as usize] |= BB_SQUARE[square],
            'n' => board.pieces_bitboards[Sides::Black as usize][Pieces::Knight as usize] |= BB_SQUARE[square],
            'N' => board.pieces_bitboards[Sides::White as usize][Pieces::Knight as usize] |= BB_SQUARE[square],
            'p' => board.pieces_bitboards[Sides::Black as usize][Pieces::Pawn as usize] |= BB_SQUARE[square],
            'P' => board.pieces_bitboards[Sides::White as usize][Pieces::Pawn as usize] |= BB_SQUARE[square],
            '1'..='8' => {
                if let Some(s) = c.to_digit(10){
                    file += s as usize;
                }
            }
            SPLITTER => {
                if file != 8 {
                    return Err(FenError::Part1);
                }
                rank -= 1;
                file = 0;
            }
            _ => return Err(FenError::Part1),
        };

        if("kqrbnpKQRBNP".contains(c)){
            file += 1;
        }
    }

    Ok(())
}

fn parse_side_from_fen (board: &mut Board, side_fen: &str) {
    if(side_fen.len() != 1){
        return Err(FenError::Part2);
    }
    if let Some(s) = side_fen.chars().next() {
        match s {
            'w' => board.game_state.active_color = Sides::White,
            'b' => board.game_state.active_color = Sides::Black,
            _ => return Err(FenError::Part2)
        }
        Ok(())
    }

    Err(FenError::Part2)
}

fn parse_castling_from_fen(board: &mut Board, castling_fen: &str) {
    if(!(1..=4).contains(castling_fen.len())){
        return Err(FenError::Part3);
    }

    for c in castling_fen.chars() {
        match c {
            'K' => board.game_state.castling_rights |= Permissions::WK,
            'Q' => board.game_state.castling_rights |= Permissions::WQ,
            'k' => board.game_state.castling_rights |= Permissions::BK,
            'q' => board.game_state.castling_rights |= Permissions::BQ,
            '-' => (),
            _ => return Err(FenError::Part3),
        }
    }

    Ok(())
}

fn parse_enpassant_from_fen (board: &mut Board, enpassant_fen: &str) {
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
                board.game_state.en_passant = Some(Square::from(n));
                return Ok(());
            }
            _ => return Err(FenError::Part4),
        };
    }

    Err(FenError::Part4)
}

fn half_move_clock(board: &mut Board, part: &str) {
    if (1..=3).contains(&part.len())
        && let Ok(x) = part.parse::<u8>()
        && x <= 100
    {
        board.game_state.halfmove_clock = x;
        return Ok(());
    }

    Err(FenError::Part5)
}

fn full_move_number(board: &mut Board, part: &str) {
    if !part.is_empty()
        && part.len() <= 4
        && let Ok(x) = part.parse::<u16>()
        && x <= (2048 as u16)
    {
        board.game_state.fullmove_number = x;
        return Ok(());
    }

    Err(FenError::Part6)
}   