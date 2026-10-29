#[derive(Clone, Copy)]
pub enum Pieces {
    King = 0,
    Queen = 1,
    Rook = 2,
    Bishop = 3,
    Knight = 4,
    Pawn = 5,
    None = 6
}

impl Pieces {
    pub fn new_list() -> [Pieces;64] {
        [Pieces::None; 64]
    }

    pub fn idx(self) -> usize {
        self as usize
    }
}

impl From<usize> for Pieces {
    #[inline(always)]
    fn from(value: usize)-> Self {
        match value {
            0 => Pieces::King,
            1 => Pieces::Queen,
            2 => Pieces::Rook,
            3 => Pieces::Bishop,
            4 => Pieces::Knight,
            5 => Pieces::Pawn,
            6 => Pieces::None,
            _ => Pieces::None //i know this is wrng but fk it not handling option every time 
        }
    }
}