import { createContext, useContext, useReducer, type Dispatch, type ReactNode } from "react"
import { applyMove, decodeMove, type Move } from "../component/chess/moveUtils"
import type { GameView } from "../gameTypes"

type Position = {
  board: (string | null)[]
  lastMove: Move | null
}

type Game = {
  view: GameView | null
  position: Position | null
}

type Event =
  | { type: "state"; view: GameView; board?: (string | null)[] }
  | { type: "move"; move: number }
  | { type: "disconnected" }

const initial: Game = { view: null, position: null }

function update(game: Game, event: Event): Game {
  if (event.type === "disconnected") return initial
  if (event.type === "state") {
    return {
      view: event.view,
      position: event.board ? { board: event.board, lastMove: null } : game.position,
    }
  }
  // Apply the same confirmed move for the local player and the opponent.
  if (!game.position) return game
  const move = decodeMove(event.move)
  const board = applyMove(game.position.board, move)
  return { ...game, position: { board, lastMove: move } }
}

const GameContext = createContext<(Game & { dispatch: Dispatch<Event> }) | null>(null)

export function GameProvider({ children }: { children: ReactNode }) {
  const [game, dispatch] = useReducer(update, initial)
  return <GameContext.Provider value={{ ...game, dispatch }}>{children}</GameContext.Provider>
}

export function useGame() {
  const game = useContext(GameContext)
  if (!game) throw new Error("GameProvider is missing")
  return game
}
