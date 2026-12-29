use super::messages::{Request, Response};
use crate::chess::{
    base::square::Square, board::board::Board, chess_move::get_moves::get_moves,
    move_generation::structs::MoveGenerator,
};

pub(super) fn handle_request(board: &mut Board, mg: &MoveGenerator, text: &str) -> Response {
    let Ok(request) = serde_json::from_str::<Request>(text) else {
        return Response::Error {
            message: "Invalid chess request",
        };
    };

    match request {
        Request::SendMoves { square } => {
            if square >= 64 {
                return Response::Error {
                    message: "Invalid square",
                };
            }
            let moves = get_moves(mg, board, Square::from(square))
                .into_iter()
                .map(|m| m.encoded())
                .collect();
            Response::Moves { square, moves }
        }
        Request::MoveMade { r#move: encoded } => {
            let from = Square::from(((encoded >> 6) & 63) as usize);
            // Only execute the engine's move, including its capture and special flags.
            let Some(mov) = get_moves(mg, board, from)
                .into_iter()
                .find(|m| m.encoded() == encoded)
            else {
                return Response::Error {
                    message: "Invalid move",
                };
            };
            if board.history.count >= board.history.list.len()
                || board.game_state.halfmove_clock == u8::MAX
            {
                return Response::Error {
                    message: "Board history limit reached",
                };
            }
            board.make(mov, mg);
            board.change_side();
            Response::Move { r#move: encoded }
        }
    }
}
