#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    Red,
    Blue,
    Green,
    Yellow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[derive(serde::Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Card {
    Number(Color, usize),
    Reverse(Color),
    DrawTwo(Color),
    Wild,
}

impl Card {
    pub fn get_number(&self) -> Option<usize> {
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