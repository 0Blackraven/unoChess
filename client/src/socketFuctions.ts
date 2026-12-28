import { useCachedMoves } from "./hooooooooooks/MoveCacheContext";
import { useSocketContext } from "./hooooooooooks/SocketContext";

export function useSocketFunctions() {
  const { socket, cancelRequests } = useSocketContext();
  const { clearCache } = useCachedMoves();

  function send(message: { type: "send_moves"; square: number } | { type: "movemade"; move: number }) {
    if (socket.current?.readyState !== WebSocket.OPEN) throw new Error("Socket not connected");
    socket.current.send(JSON.stringify(message));
  }

  function requestMoves(square: number) {
    send({ type: "send_moves", square });
  }

  function moveMade(move: number) {
    send({ type: "movemade", move });
    cancelRequests("Board position changed");
    clearCache();
  }

  return { requestMoves, moveMade };
}
