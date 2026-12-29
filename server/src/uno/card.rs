#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Red,
    Blue,
    Green,
    Yellow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    Number(Color, u8),
    Reverse(Color),
    DrawTwo(Color),
    Wild,
}

impl Card {
    pub fn get_number(&self) -> Option<u8> {
        match self {
            Card::Number(_, n ) => Some(*n),
            _ => None
        }
    }

    pub fn get_colour(&self) -> Option<Color> {
        match self{
            Card::Wild => None,
            Card::Number(color, _)
            | Card::Reverse(color)
            | Card::DrawTwo(color) => Some(*color),
        }
    }
}