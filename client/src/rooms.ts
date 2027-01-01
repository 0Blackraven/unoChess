export type RoomAction = "create" | "join" | "random"

const backend = new URL(import.meta.env.VITE_BACKEND_URL || window.location.origin)
const secure = backend.protocol === "https:" || backend.protocol === "wss:"
backend.protocol = secure ? "https:" : "http:"

export function warmUpServer() {
  // Room requests report their own errors if the server is still unavailable.
  void fetch(new URL("/", backend), { cache: "no-store" }).catch(() => {})
}

function playerId() {
  let id = sessionStorage.getItem("player_id")
  if (!id) {
    id = crypto.randomUUID()
    sessionStorage.setItem("player_id", id)
  }
  return id
}

export function isRandomRoom(room: string) {
  return sessionStorage.getItem(`random-seat:${room}`) !== null
}

export async function enterRoom(action: RoomAction, roomId: string) {
  // A duplicated tab inherits sessionStorage. Give a new search its own seat,
  // but keep that seat unchanged for reloads and WebSocket reconnects.
  const id = action === "random" ? crypto.randomUUID() : playerId()
  const response = await fetch(new URL(`/api/rooms/${action}`, backend), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({
      player_id: id,
      room_type: action === "create" ? "private" : undefined,
      room_id: action === "join" ? roomId.trim() : undefined,
    }),
  })
  if (!response.ok) throw new Error("Could not reach the room server. Please try again.")
  const result = await response.json()
  if (!result.success || !result.room_id) throw new Error(result.message || "Could not enter room")
  if (action === "random") sessionStorage.setItem(`random-seat:${result.room_id}`, id)
  sessionStorage.setItem("room_id", result.room_id)
  return result.room_id as string
}

export function socketUrl(roomId: string) {
  const url = new URL(`/ws/${encodeURIComponent(roomId)}`, backend)
  url.protocol = secure ? "wss:" : "ws:"
  url.searchParams.set("player_id", sessionStorage.getItem(`random-seat:${roomId}`) ?? playerId())
  return url
}
