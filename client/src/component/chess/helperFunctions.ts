// FEN starts at a8. The board array starts at a1, regardless of the viewer's side.
export function parseFen(fen: string): (string | null)[] {
  const ranks = fen.trim().split(/\s+/)[0].split("/")
  if (ranks.length !== 8) throw new Error("Invalid FEN rank count")
  const board: (string | null)[] = []
  for (const rank of ranks.reverse()) {
    const start = board.length
    for (const token of rank) {
      if (/^[1-8]$/.test(token)) board.push(...Array(Number(token)).fill(null))
      else if (/^[kqrbnp]$/i.test(token)) board.push(token)
      else throw new Error("Invalid FEN piece")
    }
    if (board.length - start !== 8) throw new Error("Invalid FEN rank width")
  }
  return board
}
