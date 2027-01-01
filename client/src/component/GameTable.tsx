import { useCallback, useState } from "react"
import CardShuffle from "./CardShuffle"
import CardMotion from "./CardMotion"
import Chessboard from "./chess/chessboard"
import ColourPicker from "./ColourPicker"
import Deck from "./Deck"
import DiscardPile from "./DiscardPile"
import GameHeader from "./GameHeader"
import GameNotification from "./GameNotification"
import GameOver from "./GameOver"
import OpponentCards from "./OpponentCards"
import OwnCards from "./OwnCards"
import PlayerBar from "./PlayerBar"
import WaitingRoom from "./WaitingRoom"
import type { GameView } from "../gameTypes"
import { useGame } from "../hooooooooooks/GameContext"
import { useSocketContext } from "../hooooooooooks/SocketContext"
import { useSocketFunctions } from "../socketFuctions"

function turnPrompt(view: GameView) {
  if (view.result) return "Game over"
  if (view.role !== view.active_side) return "Opponent’s turn"
  switch (view.phase) {
    case "uno_turn": return "Play a card"
    case "king_recovery": return view.message || "Play Reverse to restore your king"
    case "wild_turn": return "Choose a colour"
    case "draw_two_turn": return "Choose two cards to exchange"
    case "forced_discard": return "Choose a card to discard"
    case "skip_chess_turn": return "No chess moves"
    case "chess_turn": {
      const n = view.active_number
      return n ? `Move from file ${"ABCDEFGH"[n - 1]} or rank ${n}` : "Move any piece"
    }
    default: return ""
  }
}

export default function GameTable({ room }: { room: string }) {
  const { view, position, discards } = useGame()
  const { busy } = useSocketContext()
  const { confirmSkip } = useSocketFunctions()
  const dealKey = `dealt:${room}`
  const [dealt, setDealt] = useState(() => sessionStorage.getItem(dealKey) !== null)
  const finishDeal = useCallback(() => {
    sessionStorage.setItem(dealKey, "1")
    setDealt(true)
  }, [dealKey])
  const opponent = view?.role === "white" ? "black" : "white"
  const mine = view && view.role === view.active_side && !view.result
  const dealing = !dealt && !view?.result

  return (
    <main
      className="flex min-h-dvh flex-col text-[15px] leading-[1.3] font-medium text-[#fff6df] [font-family:'Segoe_UI',sans-serif]
        [background:radial-gradient(ellipse_at_50%_42%,#ffca801c,#230c0444_64%,#140703aa),repeating-linear-gradient(0deg,#1c070677,#ffcfa124_2px,transparent_4px,#3c13061a_145px,#1e080644_146px),url('/walnut.svg')_center/1200px_800px,#693a22]
        [--board:clamp(260px,min(60vw,(100dvh_-_146px)/1.36),648px)]
        [--card-width:calc(var(--board)*.19)]
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:[--board:min(96vw,max(244px,(100dvh_-_160px)/1.57))]
        [@media(max-height:510px)_and_(min-width:461px)]:[--board:min(58vw,max(208px,(100dvh_-_78px)/1.36))]"
    >
      <GameHeader room={room} />
      <GameNotification />
      {!view || !position || (!view.ready && !view.result) ? (
        <WaitingRoom room={room} />
      ) : (
        <div
          inert={dealing}
          className="relative m-auto grid w-[min(100%,var(--board)*1.95)] grid-cols-[1fr_var(--board)_1fr] items-center pb-[calc(var(--card-width)*.31)]
            [grid-template-areas:'.__opponent__.'_'discard_board_deck'_'.__local__.'_'hand_hand_hand']
            [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:w-(--board)
            [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:grid-cols-[22%_56%_22%]
            [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:gap-y-2
            [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:[grid-template-areas:'opponent_opponent_opponent'_'board_board_board'_'discard_local_deck'_'hand_hand_hand']"
        >
          <PlayerBar name="Opponent" side={opponent}>
            <OpponentCards count={opponent === "white" ? view.white_count : view.black_count} />
          </PlayerBar>
          <DiscardPile card={view.current_card} colour={view.active_colour} />
          <div data-board className="relative aspect-square w-(--board) overflow-hidden rounded-[5px] [grid-area:board]
            shadow-[0_0_0_2px_#2f1c10,0_0_0_4px_#ffe0a24a,0_6px_9px_#18080066,0_15px_45px_#10050055]">
            <Chessboard view={view} board={position.board} lastMove={position.lastMove} />
            {mine && view.phase === "forced_discard" && (
              <p role="status" className="pointer-events-none absolute inset-x-0 top-1/2 z-20 -translate-y-1/2 bg-[#23130bef] px-4 py-5 text-center text-sm font-bold text-amber-100 shadow-xl sm:text-base">
                {view.message || "NO CARD MATCHES FOUND YOUR CARD WILL BE DISCARDED"}
              </p>
            )}
            {mine && view.phase === "wild_turn" && <ColourPicker />}
            {mine && view.phase === "skip_chess_turn" && (
              <div className="absolute inset-0 z-20 grid place-content-center gap-3 bg-black/55 p-4 text-center">
                <p className="font-semibold">No pieces can move with this card.</p>
                <button onClick={confirmSkip} disabled={busy} className="cursor-pointer rounded-lg bg-[#fff6df] p-3 font-bold text-[#271407]">End turn</button>
              </div>
            )}
            {view.result && <GameOver view={view} />}
          </div>
          <Deck count={view.deck_count} />
          <PlayerBar name="You" side={view.role} local>
            <span role="status" className="ml-auto text-sm font-semibold [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:w-full text-center">
              {turnPrompt(view)}
            </span>
          </PlayerBar>
          <OwnCards key={view.phase} cards={view.hand} phase={mine ? view.phase : null} playable={view.playable_cards} />
          {dealing ? <CardShuffle role={view.role} onFinish={finishDeal} /> : (
            <CardMotion view={view} discards={discards} />
          )}
        </div>
      )}
    </main>
  )
}
