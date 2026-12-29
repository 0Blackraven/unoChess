// Matches ChessMove in the Rust engine. Piece 6 means no piece.
const pieces = ["K", "Q", "R", "B", "N", "P", null] as const;

export function decodeMove(encoded: number) {
  return {
    encoded,
    to: encoded & 63,
    from: (encoded >>> 6) & 63,
    piece: pieces[(encoded >>> 12) & 7],
    captured: pieces[(encoded >>> 15) & 7],
    promotion: pieces[(encoded >>> 18) & 7],
    enPassant: Boolean(encoded & (1 << 21)),
    doubleStep: Boolean(encoded & (1 << 22)),
    castling: Boolean(encoded & (1 << 23)),
  };
}

export type Move = ReturnType<typeof decodeMove>;

export function applyMove(board: (string | null)[], move: Move) {
  const { from, to, promotion, enPassant, castling } = move;
  const next = [...board];
  const piece = board[from];
  next[from] = null;
  next[to] = promotion ? (piece === "P" ? promotion : promotion.toLowerCase()) : piece;

  if (enPassant) next[to ^ 8] = null;
  if (castling) {
    const kingSide = to > from;
    const rookFrom = from + (kingSide ? 3 : -4);
    const rookTo = from + (kingSide ? 1 : -1);
    next[rookTo] = next[rookFrom];
    next[rookFrom] = null;
  }
  return next;
}
