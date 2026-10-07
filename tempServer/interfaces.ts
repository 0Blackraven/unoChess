import type { Socket } from "socket.io"

export interface Game {
    player1: string,
    player2: string,
    winner: string,
    moves: Move[],
    CapturedPiecesByPlayer1: Piece[],
    CapturedPiecesByPlayer2: Piece[],
    gameId: string
}

export interface Move {
    player: string,
    to: string,
    from: string,
    piece: Piece
}

export enum Piece {
    Soldier,
    King,
    Queen,
    Bishop,
    Rook,
    Knight,
}

export interface Room {
    player1 : Socket,
    player2 : Socket,
    roomId: string
}

const startingFen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"; //actual starting fen