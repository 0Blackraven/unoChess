import { useLayoutEffect, useRef, useState } from "react"
import type { GameView } from "../../gameTypes"
import { useSocketContext } from "../../hooooooooooks/SocketContext"
import { useSocketFunctions } from "../../socketFuctions"
import PromotionPicker from "../PromotionPicker"
import { ChessPiece } from "./chesspiece"
import { decodeMove, type Move } from "./moveUtils"

// Only the display order changes. The server always numbers a1 as zero.
const whiteSquares = Array.from({ length: 64 }, (_, i) => i ^ 56)
const blackSquares = [...whiteSquares].reverse()

type BoardProps = {
  view: GameView
  board: (string | null)[]
  lastMove: Move | null
}

function useFlipAnimation(move: Move | null) {
  const cells = useRef<(HTMLButtonElement | null)[]>([])
  const previous = useRef(move)

  useLayoutEffect(() => {
    const changed = move !== previous.current
    previous.current = move
    if (!move || !changed || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return
    const first = cells.current[move.from]?.getBoundingClientRect()
    const target = cells.current[move.to]
    if (!first || !target) return
    const last = target.getBoundingClientRect()
    const x = first.left - last.left
    const y = first.top - last.top
    target.firstElementChild?.animate(
      [{ transform: `translate(${x}px, ${y}px)` }, { transform: "translate(0, 0)" }],
      { duration: Math.min(250, Math.max(100, Math.hypot(x, y) * 0.8)), easing: "ease-out" },
    )
  }, [move])

  return cells
}

type Selection = { view: GameView; from: number; promotions?: Move[] }

export default function Chessboard({ view, board, lastMove }: BoardProps) {
  const cells = useFlipAnimation(lastMove)
  const { busy, options } = useSocketContext()
  const { requestMoves, moveMade } = useSocketFunctions()
  const [selection, setSelection] = useState<Selection | null>(null)
  const white = view.role === "white"
  const active = view.ready && view.phase === "chess_turn" && view.active_side === view.role
  const number = view.current_card.kind === "number" ? view.current_card.value[1] : null
  // Any new server state invalidates the previous selection, including an explicit resync.
  const selected = selection?.view === view ? selection : null
  const moves = options && options.square === selected?.from ? options.moves.map(decodeMove) : []

  function eligible(id: number) {
    return number === null || id % 8 === number - 1 || Math.floor(id / 8) === number - 1
  }

  function submit(move: Move) {
    setSelection(null)
    moveMade(move.encoded)
  }

  function select(id: number) {
    if (!active || busy) return
    if (selected?.from === id) {
      setSelection(null)
      return
    }
    const piece = board[id]
    if (piece && (piece === piece.toUpperCase()) === white) {
      if (!eligible(id)) return
      setSelection({ view, from: id })
      requestMoves(id)
      return
    }
    if (!selected) return
    const choices = moves.filter(move => move.to === id)
    if (!choices.length) return
    if (choices[0].promotion) setSelection({ ...selected, promotions: choices })
    else submit(choices[0])
  }

  function highlight(id: number) {
    if (!active) return ""
    if (selected?.from === id) return "bg-yellow-400/50"
    const move = moves.find(move => move.to === id)
    if (move) return move.captured || move.enPassant ? "bg-red-500/40" : "bg-green-500/40"
    return number && eligible(id) ? "bg-yellow-300/25" : ""
  }

  return (
    <div id="main" className="relative grid size-full grid-cols-8 grid-rows-8">
      {(white ? whiteSquares : blackSquares).map(id => {
        const dark = (id + Math.floor(id / 8)) % 2 === 0
        const piece = board[id]
        const square = "abcdefgh"[id % 8] + (1 + Math.floor(id / 8))
        return (
          <div key={id} className={dark ? "bg-(--darkCell)" : "bg-(--lightCell)"}>
            <button
              type="button"
              id={String(id)}
              ref={cell => { cells.current[id] = cell }}
              aria-label={piece ? `${square} ${piece}` : square}
              aria-pressed={selected?.from === id}
              disabled={!active || busy}
              onClick={() => select(id)}
              className={`block size-full enabled:cursor-pointer focus-visible:outline-2 focus-visible:-outline-offset-2 ${highlight(id)}`}
            >
              {piece && <ChessPiece piece={piece} />}
            </button>
          </div>
        )
      })}
      {selected?.promotions && (
        <PromotionPicker
          moves={selected.promotions}
          side={view.role}
          onSelect={submit}
          onCancel={() => setSelection({ view, from: selected.from })}
        />
      )}
    </div>
  )
}
