import { useState, type CSSProperties } from "react"
import type { Phase } from "../gameTypes"
import { useSocketContext } from "../hooooooooooks/SocketContext"
import { useSocketFunctions } from "../socketFuctions"
import Card, { cardLabel, type CardFace } from "./Card"

export default function OwnCards({ cards, phase }: { cards: CardFace[]; phase: Phase | null }) {
  const { busy } = useSocketContext()
  const { playCard, forcedDiscard, discardTwo } = useSocketFunctions()
  const [first, setFirst] = useState<number | null>(null)
  const enabled = !busy && (phase === "uno_turn" || phase === "forced_discard" || phase === "draw_two_turn")

  function choose(index: number) {
    if (phase === "uno_turn") playCard(index)
    if (phase === "forced_discard") forcedDiscard(index)
    if (phase === "draw_two_turn") {
      if (first !== null && first !== index) discardTwo(first, index)
      setFirst(first === null ? index : null)
    }
  }

  return (
    <ul className="flex items-center justify-center pt-[calc(var(--card-width)*.1)] [grid-area:hand]" aria-label="Your hand">
      {cards.map((card, index) => {
        const offset = index - (cards.length - 1) / 2
        return (
          <li
            key={index}
            style={{ "--offset": offset } as CSSProperties}
            className="w-(--card-width) translate-y-[calc(var(--offset)*var(--offset)*2.5%)] rotate-[calc(var(--offset)*6deg)]
              not-first:ml-[calc(var(--card-width)*-.14)] focus-within:z-10 hover:z-10"
          >
            <button
              type="button" onClick={() => choose(index)} disabled={!enabled}
              aria-label={phase === "forced_discard" ? `Discard ${cardLabel(card)}` : cardLabel(card)}
              aria-pressed={phase === "draw_two_turn" ? first === index : undefined}
              className="block w-full rounded-[10%] transition-transform duration-[160ms] enabled:cursor-pointer enabled:hover:-translate-y-[9%]
                enabled:hover:scale-106 focus-visible:ring-4 aria-pressed:-translate-y-[12%] aria-pressed:ring-4 aria-pressed:ring-amber-300 motion-reduce:transition-none"
            >
              <Card face={card} />
            </button>
          </li>
        )
      })}
    </ul>
  )
}
