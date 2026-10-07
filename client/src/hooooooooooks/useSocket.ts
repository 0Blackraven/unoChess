import { useEffect, useRef, useState } from "react";

const backendUrl = import.meta.env.VITE_BACKEND_URL;

export const useChessSocket = () => {
  const socketRef = useRef<WebSocket | null>(null);

  const [isConnected, setIsConnected] = useState(false);

  useEffect(() => {
    const socket = new WebSocket(
      backendUrl || "ws://localhost:8080/ws"
    );

    socketRef.current = socket;

    socket.addEventListener("open", () => {
      console.log("Connected:", socket.url);
      setIsConnected(true);
    });

    socket.addEventListener("message", (event) => {
      const message = (event.data);

      console.log("Received:", message);
    });

    socket.addEventListener("close", () => {
      console.log("Disconnected");
      setIsConnected(false);
    });

    return () => {
      socket.close();
      socketRef.current = null;
    };
  }, []);

  const sendMessage = (message: string) => {
    socketRef.current?.send(message);
  };

  return {
    socket: socketRef,
    isConnected,
    sendMessage,
  };
};