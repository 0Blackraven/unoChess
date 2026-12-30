import { Link } from "react-router-dom"
import { useSocketContext } from "../hooooooooooks/SocketContext"
import { isRandomRoom } from "../rooms"

const messages = {
  connecting: "Connecting to room…",
  connected: "Waiting for your opponent",
  reconnecting: "Reconnecting…",
  offline: "Connection lost",
}

export default function WaitingRoom({ room }: { room: string }) {
  const { status, started, reconnect } = useSocketContext()
  const random = isRandomRoom(room)
  const searching = random && !started
  const heading = status !== "connected" ? messages[status]
    : started ? "Waiting for your opponent to reconnect"
    : random ? "Searching for an opponent…" : messages.connected

  function leave() {
    if (searching && sessionStorage.getItem("room_id") === room) {
      sessionStorage.removeItem("room_id")
    }
  }
  return (
    <section className="m-auto w-[min(92%,440px)] rounded-xl border border-white/20 bg-[#25160eec] p-6 text-center shadow-xl">
      <h1 role="status" className="text-xl font-bold">{heading}</h1>
      {searching ? (
        <p className="mt-3 text-sm text-[#f6dcc0]">The game starts automatically when another player joins.</p>
      ) : (
        <>
          <p className="mt-5 text-sm text-[#f6dcc0]">Room ID</p>
          <p className="mt-1 font-mono text-sm break-all select-all">{room}</p>
        </>
      )}
      {status === "offline" && <button className="mt-4 cursor-pointer rounded-lg bg-[#fff6df] px-4 py-2 text-[#271407]" onClick={reconnect}>Retry</button>}
      <Link to="/home" replace={searching} onClick={leave} className="mt-5 block text-sm underline">
        {searching ? "Cancel search" : "Back to home"}
      </Link>
    </section>
  )
}
