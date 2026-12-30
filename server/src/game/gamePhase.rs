use crate::chess::base::side::Sides;

pub enum GamePhase {
    UnoTurn,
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
    Draw
}