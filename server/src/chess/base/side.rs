#[derive(PartialEq, Clone, Copy)]
pub enum Sides {
    White = 0,
    Black = 1
}

impl Sides {
    pub fn idx(self) -> usize {
        self as usize
    }

    pub fn other(self) -> Self {
        match self {
            Sides::Black => Sides::White,
            Sides::White => Sides::Black
        }
    }

    pub fn swap_side(&mut self) {
        *self = match self {
            Sides::Black => Sides::White,
            Sides::White => Sides::Black
        }
    }
}