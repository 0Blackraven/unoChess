import type { Colour } from "./component/Card"
import { useSocketContext } from "./hooooooooooks/SocketContext"

export function useSocketFunctions() {
  const { send } = useSocketContext()

  return {
    getState: () => send({ type: "get_state" }),
    playCard: (index: number) => send({ type: "play_card", index }),
    chooseColour: (colour: Colour) => send({ type: "choose_colour", colour }),
    discardTwo: (first: number, second: number) => send({ type: "discard_two", first, second }),
    forcedDiscard: (index: number) => send({ type: "forced_discard", index }),
    confirmSkip: () => send({ type: "confirm_skip" }),
    requestMoves: (square: number) => send({ type: "send_moves", square }),
    moveMade: (move: number) => send({ type: "movemade", move }),
  }
}
