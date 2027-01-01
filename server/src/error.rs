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

#[derive(Debug, PartialEq, Eq)]
pub enum UnoError {
    InsufficientCards,
    InvalidCardIndex,
    InvalidMove,
    EmptyDiscard,
    MissingNumberCard,
    InitialDeal,
    InitialDiscard,
}

impl fmt::Display for UnoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientCards => f.write_str("Insufficient cards"),
            Self::InvalidCardIndex => f.write_str("Invalid card index"),
            Self::InvalidMove => f.write_str("Cards do not match UNO rules"),
            Self::EmptyDiscard => f.write_str("Discard pile is empty"),
            Self::MissingNumberCard => f.write_str("Missing initial number card"),
            Self::InitialDeal => f.write_str("The starting deck must cover both hands"),
            Self::InitialDiscard => {
                f.write_str("The starting deck must contain a number card after dealing")
            }
        }
    }
}

impl std::error::Error for UnoError {}

#[derive(Debug, PartialEq, Eq)]
pub enum ChessError {
    InvalidMove,
    InvalidSquare,
    StartingPosition,
    InvalidCastle,
    InvalidCastleUndo,
    InvalidSquareMask,
    FileIndex(usize),
    RankIndex(usize),
    SquareIndex(usize),
}

impl fmt::Display for ChessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMove => f.write_str("Invalid chess move"),
            Self::InvalidSquare => f.write_str("Invalid square"),
            Self::StartingPosition => f.write_str("Invalid built-in starting position"),
            Self::InvalidCastle => f.write_str("Error moving rook during castling."),
            Self::InvalidCastleUndo => f.write_str("Error: Reversing castling rook move."),
            Self::InvalidSquareMask => f.write_str("Bitboard must contain exactly one set bit"),
            Self::FileIndex(index) => write!(f, "Invalid usize for File: {index}"),
            Self::RankIndex(index) => write!(f, "Invalid usize for Rank: {index}"),
            Self::SquareIndex(index) => write!(f, "Invalid usize for Square: {index}"),
        }
    }
}

impl std::error::Error for ChessError {}

#[derive(Debug, PartialEq, Eq)]
pub enum GameError {
    ExpectedCard,
    ReverseRequired,
    ExpectedColour,
    CannotSkip,
    ExpectedExchange,
    InvalidExchange,
    ExpectedDiscard,
    MatchingCardAvailable,
    ExpectedChessMove,
    OutsideMask,
    NotYourTurn,
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ExpectedCard => f.write_str("Expected a card play"),
            Self::ReverseRequired => f.write_str("Play a matching Reverse to restore your king"),
            Self::ExpectedColour => f.write_str("Expected a Wild colour choice"),
            Self::CannotSkip => f.write_str("Cannot skip this action"),
            Self::ExpectedExchange => f.write_str("Expected a Draw Two exchange"),
            Self::InvalidExchange => f.write_str("Select two different cards in hand"),
            Self::ExpectedDiscard => f.write_str("Expected a forced discard"),
            Self::MatchingCardAvailable => f.write_str("A matching card is available"),
            Self::ExpectedChessMove => f.write_str("Expected a chess move"),
            Self::OutsideMask => f.write_str("Origin outside the card mask"),
            Self::NotYourTurn => f.write_str("Not your turn"),
        }
    }
}

impl std::error::Error for GameError {}

#[derive(Debug, PartialEq, Eq)]
pub enum RoomError {
    MissingPlayerId,
    NotFound,
    Full,
    OwnRoom,
    NotMember,
    AlreadyConnected,
    WaitingForOpponent,
}

impl fmt::Display for RoomError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPlayerId => f.write_str("Player ID is required"),
            Self::NotFound => f.write_str("Room not found"),
            Self::Full => f.write_str("Room is already full"),
            Self::OwnRoom => f.write_str("You cannot join your own room"),
            Self::NotMember => f.write_str("Player not in room"),
            Self::AlreadyConnected => f.write_str("Player already connected"),
            Self::WaitingForOpponent => f.write_str("Waiting for the other player to connect"),
        }
    }
}

impl std::error::Error for RoomError {}

#[derive(Debug, PartialEq, Eq)]
pub enum SocketError {
    InvalidRequest,
    UpgradeFailed,
}

impl fmt::Display for SocketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRequest => f.write_str("Invalid WebSocket request"),
            Self::UpgradeFailed => f.write_str("WebSocket upgrade failed"),
        }
    }
}

impl std::error::Error for SocketError {}

#[derive(Debug, PartialEq, Eq)]
pub enum ServerError {
    Bind,
    Serve,
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bind => f.write_str("Failed to bind to address"),
            Self::Serve => f.write_str("axum serve failed"),
        }
    }
}

impl std::error::Error for ServerError {}
