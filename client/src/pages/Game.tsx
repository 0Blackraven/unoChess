import { Navigate, useSearchParams } from "react-router-dom"
import GameTable from "../component/GameTable"
import { GameProvider } from "../hooooooooooks/GameContext"
import { MoveCacheProvider } from "../hooooooooooks/MoveCacheContext"
import { SocketProvider } from "../hooooooooooks/SocketContext"

export default function Game() {
  const [params] = useSearchParams()
  const room = params.get("room") || sessionStorage.getItem("room_id")
  if (!room) return <Navigate to="/home" replace />
  return (
    <GameProvider key={room}>
      <MoveCacheProvider>
        <SocketProvider room={room}>
          <GameTable room={room} />
        </SocketProvider>
      </MoveCacheProvider>
    </GameProvider>
  )
}
