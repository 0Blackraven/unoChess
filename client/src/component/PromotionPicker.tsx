import { useEffect, useRef } from "react"
import type { Side } from "../gameTypes"
import { ChessPiece } from "./chess/chesspiece"
import type { Move } from "./chess/moveUtils"

type PromotionProps = {
  moves: Move[]
  side: Side
  onSelect: (move: Move) => void
  onCancel: () => void
}

const names: Record<string, string> = { Q: "Queen", R: "Rook", B: "Bishop", N: "Knight" }

export default function PromotionPicker({ moves, side, onSelect, onCancel }: PromotionProps) {
  const dialog = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const element = dialog.current
    element?.showModal()
    return () => element?.close()
  }, [])

  return (
    <dialog ref={dialog} onCancel={onCancel} aria-labelledby="promotion-title"
      className="m-auto w-[min(92%,360px)] rounded-xl bg-[#fff7e8] p-5 text-center text-[#382111] shadow-xl backdrop:bg-black/50">
      <h2 className="mb-4 text-lg font-bold" id="promotion-title">Promote your pawn</h2>
      <div className="grid grid-cols-4 gap-2">
        {moves.map(move => {
          const piece = move.promotion
          if (!piece) return null
          return (
            <button key={move.encoded} onClick={() => onSelect(move)} className="cursor-pointer rounded-lg p-1 text-xs font-semibold hover:bg-[#d9e5c2]">
              <span className="block aspect-square">
                <ChessPiece piece={side === "white" ? piece : piece.toLowerCase()} />
              </span>
              {names[piece]}
            </button>
          )
        })}
      </div>
      <button onClick={onCancel} className="mt-4 cursor-pointer px-4 py-2 text-sm underline">Cancel</button>
    </dialog>
  )
}
