#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colour {
    Red,
    Blue,
    Green,
    Yellow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    Number(Colour, u8),
    Reverse(Colour),
    DrawTwo(Colour),
    Wild,
}