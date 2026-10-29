use std::fmt;

#[derive(Debug)]
pub enum FenError {
    IncorrectLength,
    Part1,
    Part2,
    Part3,
    Part4,
    Part5,
    Part6,
}

impl fmt::Display for FenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FenError::IncorrectLength => write!(f, "FEN string has incorrect number of parts"),
            FenError::Part1 => write!(f, "Invalid piece placement in FEN (part 1)"),
            FenError::Part2 => write!(f, "Invalid active side in FEN (part 2)"),
            FenError::Part3 => write!(f, "Invalid castling rights in FEN (part 3)"),
            FenError::Part4 => write!(f, "Invalid en passant square in FEN (part 4)"),
            FenError::Part5 => write!(f, "Invalid halfmove clock in FEN (part 5)"),
            FenError::Part6 => write!(f, "Invalid fullmove number in FEN (part 6)"),
        }
    }
}

impl std::error::Error for FenError {}
