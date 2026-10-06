import { useEffect, useRef, useState } from "react";
import { io, Socket } from "socket.io-client";

const frontendUrl = import.meta.env.FRONTEND;

export const useChessSocket = () => {
  const socketRef = useRef<Socket | null>(null);

  const [isConnected, setIsConnected] = useState(false);

  useEffect(() => {
    const socket = io(frontendUrl || "http://localhost:8080");

    socketRef.current = socket;

    socket.on("connect", () => {
      console.log("Connected:", socket.id);
      setIsConnected(true);
    });

    socket.on("disconnect", () => {
      console.log("Disconnected");
      setIsConnected(false);
    });

    return () => {
      socket.disconnect();
      socketRef.current = null;
    };
  }, []);

  return {
    socket: socketRef,
    isConnected,
  };
};