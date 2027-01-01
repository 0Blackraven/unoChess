import { useEffect, useState } from "react"
import { Link, useNavigate } from "react-router-dom"
import { enterRoom, warmUpServer, type RoomAction } from "../rooms"

export default function Home() {
  const navigate = useNavigate()
  const [room, setRoom] = useState("")
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState("")
  const previous = sessionStorage.getItem("room_id")

  useEffect(() => {
    // Avoid a duplicate request during Strict Mode's development remount.
    const timer = window.setTimeout(warmUpServer, 0)
    return () => window.clearTimeout(timer)
  }, [])

  async function open(action: RoomAction) {
    if (busy) return
    setBusy(true)
    setError("")
    try {
      const id = await enterRoom(action, room)
      navigate(`/game?room=${encodeURIComponent(id)}`)
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : "Failed to join room")
      setBusy(false)
    }
  }

  return (
    <main className="grid min-h-dvh place-items-center bg-[#693a22] bg-[url('/walnut.svg')] p-5 text-[#fff6df]">
      <section className="w-full max-w-sm rounded-2xl border border-[#ffe3ae44] bg-[#28160ef2] p-7 shadow-2xl">
        <h1 className="mb-7 flex items-center justify-center gap-2 text-3xl font-black tracking-tight italic">
          <img src="/pieces/white/knight.svg" alt="" className="size-12" /> UNO Chess
        </h1>
        <fieldset disabled={busy} className="grid gap-3 disabled:opacity-60">
          <button onClick={() => open("create")} className="cursor-pointer rounded-lg bg-[#ebecd0] py-3 font-bold text-[#312013] hover:brightness-110">Create private room</button>
          <button type="button" onClick={() => open("random")} className="cursor-pointer rounded-lg bg-[#526e39] py-3 font-semibold hover:brightness-110">Join random room</button>
          <form className="mt-3 border-t border-white/20 pt-5" onSubmit={event => { event.preventDefault(); open("join") }}>
            <label htmlFor="room" className="text-sm">Join a private room</label>
            <div className="mt-2 flex gap-2">
              <input id="room" placeholder="Room ID" value={room} onChange={event => setRoom(event.target.value)}
                className="min-w-0 flex-1 rounded-lg border border-white/30 bg-black/20 p-3" required />
              <button disabled={!room.trim()} className="cursor-pointer rounded-lg bg-[#fff6df] px-4 font-semibold text-[#312013] disabled:opacity-50">Join</button>
            </div>
          </form>
        </fieldset>
        <p className="mt-4 text-center text-xs leading-relaxed text-[#f6dcc0]">
          The server runs on Render and may take a moment to start after a period of inactivity.
        </p>
        {error && <p role="alert" className="mt-4 text-sm text-red-200">{error}</p>}
        {previous && <Link className="mt-5 block text-center text-sm underline" to={`/game?room=${encodeURIComponent(previous)}`}>Return to room</Link>}
      </section>
    </main>
  )
}
