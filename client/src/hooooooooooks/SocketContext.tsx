import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { useCachedMoves } from "./MoveCacheContext";

const backendUrl = import.meta.env.VITE_BACKEND_URL;

type Pending = {
  promise: Promise<number[]>;
  resolve: (moves: number[]) => void;
  reject: (error: Error) => void;
};

const useChessSocket = () => {
  const socketRef = useRef<WebSocket | null>(null);
  const pending = useRef(new Map<number, Pending>());
  const [isConnected, setIsConnected] = useState(false);
  const { getCache, setCache, clearCache } = useCachedMoves();

  function cancelRequests(reason: string) {
    for (const request of pending.current.values()) request.reject(new Error(reason));
    pending.current.clear();
  }

  useEffect(() => {
    const socket = new WebSocket(backendUrl || "ws://localhost:8080/ws");
    socketRef.current = socket;
    const controller = new AbortController();
    const { signal } = controller;
    const requests = pending.current;

    socket.addEventListener("open", () => setIsConnected(true), { signal });

    socket.addEventListener("message", (event) => {
      if (typeof event.data !== "string") return;
      let data;
      try {
        data = JSON.parse(event.data);
      } catch {
        return;
      }

      // Bare arrays encode the origin in bits 6–11. Empty arrays need a unique request.
      const bare = Array.isArray(data);
      if (!bare && data?.type !== "moves") return;
      const moves = bare ? data : data.moves;
      if (!Array.isArray(moves)) return;
      const square = !bare ? data.square : moves.length
        ? (moves[0] >>> 6) & 63
        : requests.size === 1 ? requests.keys().next().value : undefined;
      if (square === undefined) return;
      const request = requests.get(square);
      if (!request) return;

      if (!moves.every(move => Number.isInteger(move) && move >= 0 &&
          move <= 0xffff_ffff && ((move >>> 6) & 63) === square)) {
        request.reject(new Error("Invalid encoded moves"));
        return;
      }

      setCache(square, moves);
      request.resolve(moves);
    }, { signal });

    socket.addEventListener("error", () => cancelRequests("Socket error"), { signal });
    socket.addEventListener("close", () => {
      setIsConnected(false);
      cancelRequests("Socket disconnected");
      clearCache();
    }, { signal });

    return () => {
      controller.abort();
      cancelRequests("Socket closed");
      socket.close();
      socketRef.current = null;
    };
  }, [clearCache, setCache]);

  function waitForMoves(square: number, send: () => void) {
    const cached = getCache(square);
    if (cached !== undefined) return Promise.resolve(cached);

    const requests = pending.current;
    const existing = requests.get(square);
    if (existing) return existing.promise;

    let resolve!: Pending["resolve"];
    let reject!: Pending["reject"];
    const promise = new Promise<number[]>((ok, fail) => {
      resolve = ok;
      reject = fail;
    });
    const timeout = window.setTimeout(() => reject(new Error("Move request timed out")), 5000);
    const result = promise.finally(() => {
      window.clearTimeout(timeout);
      if (requests.get(square)?.promise === result) requests.delete(square);
    });
    requests.set(square, { promise: result, resolve, reject });
    try {
      send();
    } catch (error) {
      reject(error instanceof Error ? error : new Error("Move request failed"));
    }
    return result;
  }

  return { socket: socketRef, isConnected, waitForMoves, cancelRequests };
};

const SocketContext = createContext<ReturnType<typeof useChessSocket> | null>(null);

export function SocketProvider({ children }: { children: ReactNode }) {
  const connection = useChessSocket();

  return (
    <SocketContext.Provider value={connection}>
      {children}
    </SocketContext.Provider>
  );
}

export function useSocketContext() {
  const connection = useContext(SocketContext);
  if (!connection) {
    throw new Error("useSocketContext must be used within SocketProvider");
  }
  return connection;
}
