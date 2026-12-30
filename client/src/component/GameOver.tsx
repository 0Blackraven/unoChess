import { Link } from "react-router-dom"
import type { GameView } from "../gameTypes"

const reasons = {
  card_only: "Six turns without a chess move.",
  halfmove_limit: "100 chess moves without a pawn move or capture.",
  fullmove_limit: "Fullmove number 2048 reached.",
}

export default function GameOver({ view }: { view: GameView }) {
  const title = view.result === "draw" ? "Draw" : view.result === view.role ? "You won" : "You lost"
  return (
    <section role="status" className="absolute inset-x-0 top-1/2 z-20 -translate-y-1/2 bg-[#23130bef] px-4 py-5 text-center shadow-xl">
      <h2 className="text-2xl font-bold">{title}</h2>
      <p className="mt-1 mb-4 text-sm">{view.draw_reason ? reasons[view.draw_reason] : "King captured."}</p>
      <Link to="/home" className="inline-block rounded-lg bg-[#fff6df] px-4 py-2 font-semibold text-[#271407]">Back to home</Link>
    </section>
  )
}
