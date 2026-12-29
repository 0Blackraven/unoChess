use crate::chess::{
    base::{
        bitboards::Bitboard,
        piece::Pieces,
        rank::Rank,
        square::Square,
    },
    board::board::Board,
    move_generation::structs::MoveGenerator,
};
use super::{
    def::ChessMove,
    structs::{
        BishopMoveList,
        KingMoveList,
        KnightMoveList,
        PawnMoveList,
        QueenMoveList,
        RookMoveList,
    },
};

/// Returns pseudo-legal moves for the active side's piece on the given square.
pub fn get_moves(mg: &MoveGenerator, board: &Board, from: Square) -> Vec<ChessMove> {
    if (board.my_pieces() & from.into_bitboard()).is_empty() {
        return Vec::new();
    }

    let (mut moves, attacks) = match board.piece_list[from.idx()] {
        Pieces::King => {
            let mut list = get_king_moves(mg, board);
            list.quiet_moves.extend(list.castles);
            (list.quiet_moves, list.attacks)
        }
        Pieces::Queen => {
            let list = get_queen_moves(mg, board, from);
            (list.quiet_moves, list.attacks)
        }
        Pieces::Rook => {
            let list = get_rook_moves(mg, board, from);
            (list.quiet_moves, list.attacks)
        }
        Pieces::Bishop => {
            let list = get_bishop_moves(mg, board, from);
            (list.quiet_moves, list.attacks)
        }
        Pieces::Knight => {
            let list = get_knight_moves(mg, board, from);
            (list.quiet_moves, list.attacks)
        }
        Pieces::Pawn => {
            let mut list = get_pawn_moves(mg, board, from);
            list.single_push.extend(list.double_push);
            (list.single_push, list.attacks)
        }
        Pieces::None => return Vec::new(),
    };
    moves.extend(attacks);
    moves
}

fn get_king_moves(mg: &MoveGenerator, board: &Board) -> KingMoveList {
    let mut moves = mg.generate_king_moves(board);
    let from = board.king_square(board.myself());
    let mut list = KingMoveList::new();

    let king_move = |index: usize, captured, castling| {
        ChessMove::new(
            Pieces::King,
            from,
            Square::from(index),
            captured,
            Pieces::None,
            false,
            false,
            castling,
        )
    };

    while let Some(index) = moves.quiet_moves.pop_LSB_from_bitboard() {
        list.quiet_moves.push(king_move(index, Pieces::None, false));
    }
    while let Some(index) = moves.attacks.pop_LSB_from_bitboard() {
        list.attacks
            .push(king_move(index, board.piece_list[index], false));
    }
    while let Some(index) = moves.castles.pop_LSB_from_bitboard() {
        list.castles.push(king_move(index, Pieces::None, true));
    }

    list
}

fn append_moves(
    out: &mut Vec<ChessMove>,
    board: &Board,
    piece: Pieces,
    from: Square,
    mut destinations: Bitboard,
) {
    while let Some(index) = destinations.pop_LSB_from_bitboard() {
        out.push(ChessMove::new(
            piece,
            from,
            Square::from(index),
            board.piece_list[index],
            Pieces::None,
            false,
            false,
            false,
        ));
    }
}

fn get_knight_moves(mg: &MoveGenerator, board: &Board, from: Square) -> KnightMoveList {
    let moves = mg.generate_knight_moves(board, from.idx());
    let mut list = KnightMoveList::new();
    append_moves(
        &mut list.quiet_moves,
        board,
        Pieces::Knight,
        from,
        moves.quiet_moves,
    );
    append_moves(
        &mut list.attacks,
        board,
        Pieces::Knight,
        from,
        moves.attacks,
    );
    list
}

fn get_bishop_moves(mg: &MoveGenerator, board: &Board, from: Square) -> BishopMoveList {
    let moves = mg.generate_bishop_moves(board, from);
    let mut list = BishopMoveList::new();
    append_moves(
        &mut list.quiet_moves,
        board,
        Pieces::Bishop,
        from,
        moves.quiet_moves,
    );
    append_moves(
        &mut list.attacks,
        board,
        Pieces::Bishop,
        from,
        moves.captures,
    );
    list
}

fn get_rook_moves(mg: &MoveGenerator, board: &Board, from: Square) -> RookMoveList {
    let moves = mg.generate_rook_moves(board, from);
    let mut list = RookMoveList::new();
    append_moves(
        &mut list.quiet_moves,
        board,
        Pieces::Rook,
        from,
        moves.quiet_moves,
    );
    append_moves(&mut list.attacks, board, Pieces::Rook, from, moves.captures);
    list
}

fn get_queen_moves(mg: &MoveGenerator, board: &Board, from: Square) -> QueenMoveList {
    let moves = mg.generate_queen_moves(board, from);
    let mut list = QueenMoveList::new();
    append_moves(
        &mut list.quiet_moves,
        board,
        Pieces::Queen,
        from,
        moves.quiet_moves,
    );
    append_moves(
        &mut list.attacks,
        board,
        Pieces::Queen,
        from,
        moves.captures,
    );
    list
}

fn get_pawn_moves(mg: &MoveGenerator, board: &Board, from: Square) -> PawnMoveList {
    let mut moves = mg.generate_pawn_moves(board, from);
    let mut list = PawnMoveList::new();

    let add_move = |out: &mut Vec<ChessMove>, index: usize, double_step: bool, en_passant: bool| {
        let to = Square::from(index);
        // En passant removes the pawn behind the empty destination in move_play.
        let captured = board.piece_list[index];
        let promotions: &[Pieces] = if matches!(to.get_rank(), Rank::R1 | Rank::R8) {
            &[Pieces::Queen, Pieces::Rook, Pieces::Bishop, Pieces::Knight]
        } else {
            &[Pieces::None]
        };
        for &promotion in promotions {
            out.push(ChessMove::new(
                Pieces::Pawn,
                from,
                to,
                captured,
                promotion,
                en_passant,
                double_step,
                false,
            ));
        }
    };

    while let Some(index) = moves.single_push.pop_LSB_from_bitboard() {
        add_move(&mut list.single_push, index, false, false);
    }
    while let Some(index) = moves.double_push.pop_LSB_from_bitboard() {
        add_move(&mut list.double_push, index, true, false);
    }
    while let Some(index) = moves.attacks.pop_LSB_from_bitboard() {
        let en_passant = board.game_state.en_passant() == Some(Square::from(index));
        add_move(&mut list.attacks, index, false, en_passant);
    }
    list
}
