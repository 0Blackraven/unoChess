import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react"
import { parseFen } from "../component/chess/helperFunctions"
import type { Discards, GameRequest } from "../gameTypes"
import { socketUrl } from "../rooms"
import { useGame } from "./GameContext"
import { useCachedMoves } from "./MoveCacheContext"

type Status = "connecting" | "connected" | "reconnecting" | "offline"

function useRoomSocket(room: string) {
  const { dispatch } = useGame()
  const { getCache, setCache, clearCache } = useCachedMoves()
  const socket = useRef<WebSocket | null>(null)
  const pending = useRef<number | null>(null)
  const selectedCards = useRef<number[]>([])
  const [busy, setBusy] = useState(false)
  const [status, setStatus] = useState<Status>("connecting")
  const [started, setStarted] = useState(false)
  const [error, setError] = useState("")
  const [attempt, setAttempt] = useState(0)
  const [options, setOptions] = useState<{ square: number; moves: number[] } | null>(null)

  const finish = useCallback(() => {
    selectedCards.current = []
    if (pending.current !== null) window.clearTimeout(pending.current)
    pending.current = null
    setBusy(false)
  }, [])

  useEffect(() => {
    const controller = new AbortController()
    const { signal } = controller
    let retries = 0
    let retryTimer: number | undefined
    let connectTimer: number | undefined

    function connect() {
      const ws = new WebSocket(socketUrl(room))
      let discards: Discards | undefined
      socket.current = ws
      connectTimer = window.setTimeout(() => ws.close(), 8000)

      ws.addEventListener("message", event => {
        try {
          const data = JSON.parse(event.data)
          if (data.type === "error") {
            setError(data.message)
            finish()
          } else if (data.type === "state") {
            const board = data.fen === undefined ? undefined : parseFen(data.fen)
            window.clearTimeout(connectTimer)
            retries = 0
            setStatus("connected")
            if (data.ready) setStarted(true)
            setError("")
            finish()
            clearCache()
            setOptions(null)
            dispatch({ type: "state", view: data, board, discards })
            discards = undefined
          } else if (data.type === "card_played" || data.type === "forced_discard" || data.type === "discarded_two") {
            // Pair the public play with the hand counts in the following state.
            discards = {
              cards: data.type === "discarded_two" ? data.cards : [data.card],
              indices: selectedCards.current,
              reversePlayed: data.type === "card_played" && data.card.kind === "reverse",
            }
          } else if (data.type === "move") {
            clearCache()
            setOptions(null)
            dispatch({ type: "move", move: data.move })
          } else if (data.type === "moves") {
            const { square, moves } = data
            if (!Array.isArray(moves) || !moves.every(move => Number.isInteger(move) &&
              move >= 0 && move <= 0xffff_ffff && ((move >>> 6) & 63) === square)) {
              throw new Error("Invalid moves")
            }
            setCache(square, moves)
            setOptions({ square, moves })
            finish()
          }
          // Other public events are followed by a personalized state for each seat.
        } catch {
          setError("Invalid response. Restoring the position…")
          ws.close()
        }
      }, { signal })

      ws.addEventListener("close", () => {
        window.clearTimeout(connectTimer)
        socket.current = null
        finish()
        clearCache()
        setOptions(null)
        dispatch({ type: "disconnected" })
        if (retries >= 4) {
          setStatus("offline")
          setError("Cannot connect. The room may be closed or your seat may already be in use.")
          return
        }
        setStatus("reconnecting")
        retryTimer = window.setTimeout(connect, 500 * 2 ** retries++)
      }, { signal })
    }

    // Defer opening so a StrictMode setup/cleanup never occupies the same seat twice.
    retryTimer = window.setTimeout(connect, 0)
    return () => {
      controller.abort()
      window.clearTimeout(retryTimer)
      window.clearTimeout(connectTimer)
      if (pending.current !== null) window.clearTimeout(pending.current)
      pending.current = null
      socket.current?.close()
      socket.current = null
      clearCache()
    }
  }, [attempt, room, dispatch, clearCache, setCache, finish])

  function send(request: GameRequest) {
    const ws = socket.current
    if (pending.current !== null || ws?.readyState !== WebSocket.OPEN) return
    setError("")
    setOptions(null)
    if (request.type === "send_moves") {
      const moves = getCache(request.square)
      if (moves) {
        setOptions({ square: request.square, moves })
        return
      }
    }
    // Never replay a mutation on timeout. Reconnect for an authoritative FEN instead.
    pending.current = window.setTimeout(() => ws.close(), 6000)
    if (request.type === "play_card" || request.type === "forced_discard") selectedCards.current = [request.index]
    if (request.type === "discard_two") selectedCards.current = [request.first, request.second]
    setBusy(true)
    ws.send(JSON.stringify(request))
  }

  function reconnect() {
    setStatus("connecting")
    setError("")
    setAttempt(value => value + 1)
  }

  return { send, options, busy, status, started, error, reconnect, clearError: () => setError("") }
}

const SocketContext = createContext<ReturnType<typeof useRoomSocket> | null>(null)

export function SocketProvider({ room, children }: { room: string; children: ReactNode }) {
  const connection = useRoomSocket(room)
  return <SocketContext.Provider value={connection}>{children}</SocketContext.Provider>
}

export function useSocketContext() {
  const connection = useContext(SocketContext)
  if (!connection) throw new Error("SocketProvider is missing")
  return connection
}
