use anyhow::{Result, ensure};

use super::messages::{GameView, Request, Response};
use crate::error::{ChessError, GameError, RoomError, SocketError};
use crate::{chess::base::square::Square, game::gameManager::GameManager, uno::hand::Player};

pub enum Delivery {
    Private(Response),
    Broadcast(Response),
}

pub fn handle_request(
    game: &mut GameManager,
    player: Player,
    text: &str,
    ready: bool,
) -> Result<Delivery> {
    let request = serde_json::from_str::<Request>(text).map_err(|_| SocketError::InvalidRequest)?;
    if matches!(request, Request::GetState) {
        return Ok(Delivery::Private(Response::State {
            state: GameView::for_client(game, player, ready, true),
        }));
    }

    ensure!(ready, RoomError::WaitingForOpponent);
    ensure!(player == game.get_active_player(), GameError::NotYourTurn);
    let event = match request {
        Request::GetState => unreachable!(),
        Request::SendMoves { square } => {
            ensure!(square < 64, ChessError::InvalidSquare);
            let moves = game
                .get_all_moves(Square::from(square))?
                .into_iter()
                .map(|m| m.encoded())
                .collect();
            return Ok(Delivery::Private(Response::Moves { square, moves }));
        }
        Request::MoveMade { r#move: encoded } => {
            game.make_chess_move(encoded)?;
            Response::Move { r#move: encoded }
        }
        Request::PlayCard { index } => Response::CardPlayed {
            card: game.play_card(index)?,
        },
        Request::ChooseColour { colour } => {
            game.choose_colour(colour)?;
            Response::ColourChosen { colour }
        }
        Request::DiscardTwo { first, second } => Response::DiscardedTwo {
            cards: game.discard_two(first, second)?,
        },
        Request::ForcedDiscard { index } => Response::ForcedDiscard {
            card: game.forced_discard(index)?,
        },
        Request::ConfirmSkip => {
            game.confirm_skip()?;
            Response::SkipConfirmed
        }
    };
    Ok(Delivery::Broadcast(event))
}
