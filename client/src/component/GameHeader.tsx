import { useRef, useState } from "react"
import { Link } from "react-router-dom"
import { useSocketContext } from "../hooooooooooks/SocketContext"
import { useSocketFunctions } from "../socketFuctions"

export default function GameHeader({ room }: { room: string }) {
  const rules = useRef<HTMLDialogElement>(null)
  const [copied, setCopied] = useState(false)
  const { busy, status } = useSocketContext()
  const { getState } = useSocketFunctions()

  async function copyRoom() {
    try {
      await navigator.clipboard.writeText(room)
      setCopied(true)
      window.setTimeout(() => setCopied(false), 1800)
    } catch {
      window.prompt("Copy room ID", room)
    }
  }

  return (
    <header
      className="flex h-[54px] items-center justify-between border-b border-[#ffe3ae33] bg-[#200e07a6] px-[clamp(16px,3vw,56px)]
        [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:h-12
        [@media(max-height:510px)_and_(min-width:461px)]:absolute
        [@media(max-height:510px)_and_(min-width:461px)]:w-full
        [@media(max-height:510px)_and_(min-width:461px)]:border-none
        [@media(max-height:510px)_and_(min-width:461px)]:bg-transparent"
    >
      <Link
        to="/home"
        className="flex items-center gap-2 text-[22px] font-black tracking-[-1px] italic [font-family:Arial,sans-serif]
          [@media(max-width:640px)_and_(orientation:portrait),(max-width:460px)]:text-[19px]
          [@media(max-height:510px)_and_(min-width:461px)]:text-[0px]"
      >
        <img className="w-[35px]" src="/pieces/white/knight.svg" alt="" />
        UNO Chess
      </Link>
      <button type="button" onClick={copyRoom} title={room}
        className="cursor-pointer rounded-md bg-black/20 px-2 py-2 text-xs font-semibold hover:bg-black/40 sm:text-sm
          [@media(max-height:510px)_and_(min-width:461px)]:hidden">
        {copied ? "ID copied" : <>Room <span className="font-mono">{room.slice(0, 8)}…</span> · Copy</>}
      </button>
      <button
        type="button"
        onClick={() => rules.current?.showModal()}
        className="flex min-h-[42px] cursor-pointer items-center gap-[7px] font-semibold hover:text-[#ffdc85]
          [@media(max-height:510px)_and_(min-width:461px)]:text-[0px]"
      >
        <svg className="w-[18px]" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" aria-hidden="true">
          <path d="M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14" />
        </svg>
        Rules
      </button>
      <dialog
        ref={rules}
        aria-labelledby="rules-title"
        className="m-auto w-[min(90%,420px)] rounded-[14px] bg-[#fff7e8] p-6 text-[#382111] backdrop:bg-[#160805aa]
          [&>p]:my-[15px] [&>p]:leading-normal"
      >
        <h2 className="text-2xl font-bold [font-family:Georgia,serif]" id="rules-title">How to play</h2>
        <p>Match the top card by colour, number or symbol, or play a Wild. If nothing matches, discard any card.</p>
        <p>A number lets you move a piece starting on its rank or file. A 4 unlocks rank 4 and file D. A Wild lets you choose a colour and move any piece.</p>
        <p>Draw Two exchanges two cards from your own hand. Select the first card, then the second to confirm.</p>
        <p>Reverse restores the board to before your opponent’s last chess move or Reverse, including undoing any later moves. Cards stay played. With nothing to undo, your turn ends.</p>
        <p>Capturing the king wins unless your opponent plays a matching Reverse. A draw occurs after six card-only turns, at a halfmove clock of 100 or at fullmove number 2048.</p>
        <p className="text-sm break-all select-all">Room ID · {room}</p>
        <button disabled={busy || status !== "connected"} onClick={() => { getState(); rules.current?.close() }}
          className="mb-4 cursor-pointer text-sm underline disabled:opacity-50">Resync board</button>
        <form method="dialog">
          <button className="min-h-[42px] cursor-pointer rounded-lg bg-[#362211] px-4 text-sm font-semibold text-[#fff6df] hover:text-[#ffdc85]">
            Back to board
          </button>
        </form>
      </dialog>
    </header>
  )
}
