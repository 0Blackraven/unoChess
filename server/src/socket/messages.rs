use serde::{Deserialize, Serialize};

use crate::{
    chess::base::side::Sides,
    game::{
        gameManager::GameManager,
        gamePhase::{DrawReason, GamePhase, GameResult},
    },
    uno::{
        card::{Card, Color},
        hand::Player,
    },
};

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Request {
    GetState,
    PlayCard {
        index: usize,
    },
    ChooseColour {
        colour: Color,
    },
    DiscardTwo {
        first: usize,
        second: usize,
    },
    ForcedDiscard {
        index: usize,
    },
    ConfirmSkip,
    SendMoves {
        square: u8,
    },
    #[serde(rename = "movemade")]
    MoveMade {
        r#move: u32,
    },
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Response {
    State {
        #[serde(flatten)]
        state: GameView,
    },
    Moves {
        square: u8,
        moves: Vec<u32>,
    },
    Move {
        r#move: u32,
    },
    CardPlayed {
        card: Card,
    },
    ColourChosen {
        colour: Color,
    },
    DiscardedTwo {
        cards: [Card; 2],
    },
    ForcedDiscard {
        card: Card,
    },
    SkipConfirmed,
    Error {
        message: String,
    },
}

// Construct a separate view for each socket. Never serialize GameManager itself.
#[derive(Serialize)]
pub struct GameView {
    ready: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    fen: Option<String>,
    role: &'static str,
    active_side: &'static str,
    phase: &'static str,
    result: Option<&'static str>,
    draw_reason: Option<DrawReason>,
    deck_count: usize,
    halfmove_clock: u8,
    fullmove_number: u16,
    current_card: Card,
    active_colour: Option<Color>,
    active_number: Option<usize>,
    white_count: usize,
    black_count: usize,
    consecutive_card_plays: u8,
    hand: Vec<Card>,
    #[serde(skip_serializing_if = "Option::is_none")]
    playable_cards: Option<Vec<usize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
}

fn side(player: Player) -> &'static str {
    match player {
        Player::Player1 => "white",
        Player::Player2 => "black",
    }
}

impl GameView {
    pub fn for_client(game: &GameManager, player: Player, ready: bool, snapshot: bool) -> Self {
        let active = game.get_active_player();
        let phase = match game.get_phase() {
            GamePhase::UnoTurn => "uno_turn",
            GamePhase::KingRecovery => "king_recovery",
            GamePhase::ChessTurn => "chess_turn",
            GamePhase::WildTurn => "wild_turn",
            GamePhase::DrawTwoTurn => "draw_two_turn",
            GamePhase::ForcedDiscard => "forced_discard",
            GamePhase::SkipChessTurn => "skip_chess_turn",
            GamePhase::TurnComplete => "turn_complete",
            GamePhase::GameOver(_) => "game_over",
        };
        let (result, draw_reason) = match game.get_phase() {
            GamePhase::GameOver(GameResult::Winner(Sides::White)) => (Some("white"), None),
            GamePhase::GameOver(GameResult::Winner(Sides::Black)) => (Some("black"), None),
            GamePhase::GameOver(GameResult::Draw(reason)) => (Some("draw"), Some(*reason)),
            _ => (None, None),
        };
        let mine = player == active;
        Self {
            ready,
            fen: snapshot.then(|| game.board.create_fen()),
            deck_count: game.uno.deck.len(),
            halfmove_clock: game.board.game_state.halfmove_clock,
            fullmove_number: game.board.game_state.fullmove_number,
            draw_reason,
            role: side(player),
            active_side: side(active),
            phase,
            result,
            current_card: game.current_card,
            active_colour: game.uno.active_colour,
            active_number: game.uno.active_number,
            white_count: game.uno.get_hand(Player::Player1).len(),
            black_count: game.uno.get_hand(Player::Player2).len(),
            consecutive_card_plays: game.consecutive_card_plays,
            hand: game.uno.get_hand(player).to_vec(),
            playable_cards: mine.then(|| game.get_playable_cards()),
            message: match game.get_phase() {
                GamePhase::ForcedDiscard if mine => {
                    Some("NO CARD MATCHES FOUND YOUR CARD WILL BE DISCARDED")
                }
                GamePhase::KingRecovery if mine => Some("Play Reverse to restore your king"),
                _ => None,
            },
        }
    }
}
