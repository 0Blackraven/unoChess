export type RoomAction = "create" | "join" | "random"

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
  const response = await fetch(`/api/rooms/${action}`, {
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
  const url = new URL(`/ws/${encodeURIComponent(roomId)}`, window.location.origin)
  url.protocol = window.location.protocol === "https:" ? "wss:" : "ws:"
  url.searchParams.set("player_id", sessionStorage.getItem(`random-seat:${roomId}`) ?? playerId())
  return url
}
