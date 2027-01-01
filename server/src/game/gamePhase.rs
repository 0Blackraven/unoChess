use crate::chess::base::side::Sides;

pub enum GamePhase {
    UnoTurn,
    KingRecovery,
    ChessTurn,
    WildTurn,
    GameOver(GameResult),
    DrawTwoTurn,
    ForcedDiscard,
    SkipChessTurn,
    TurnComplete,
}

pub enum GameResult {
    Winner(Sides),
    Draw(DrawReason),
}

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DrawReason {
    CardOnly,
    HalfmoveLimit,
    FullmoveLimit,
}
