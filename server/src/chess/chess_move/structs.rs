use super::def::ChessMove;

pub struct KingMoveList {
    pub quiet_moves: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
    pub castles: Vec<ChessMove>,
}

impl KingMoveList {
    pub fn new() -> Self {
        Self {
            quiet_moves: Vec::new(),
            attacks: Vec::new(),
            castles: Vec::new(),
        }
    }
}

pub struct KnightMoveList {
    pub quiet_moves: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
}

impl KnightMoveList {
    pub fn new() -> Self {
        Self {
            quiet_moves: Vec::new(),
            attacks: Vec::new(),
        }
    }
}

pub struct BishopMoveList {
    pub quiet_moves: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
}

impl BishopMoveList {
    pub fn new() -> Self {
        Self {
            quiet_moves: Vec::new(),
            attacks: Vec::new(),
        }
    }
}

pub struct RookMoveList {
    pub quiet_moves: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
}

impl RookMoveList {
    pub fn new() -> Self {
        Self {
            quiet_moves: Vec::new(),
            attacks: Vec::new(),
        }
    }
}

pub struct QueenMoveList {
    pub quiet_moves: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
}

impl QueenMoveList {
    pub fn new() -> Self {
        Self {
            quiet_moves: Vec::new(),
            attacks: Vec::new(),
        }
    }
}

pub struct PawnMoveList {
    pub single_push: Vec<ChessMove>,
    pub double_push: Vec<ChessMove>,
    pub attacks: Vec<ChessMove>,
}

impl PawnMoveList {
    pub fn new() -> Self {
        Self {
            single_push: Vec::new(),
            double_push: Vec::new(),
            attacks: Vec::new(),
        }
    }
}
