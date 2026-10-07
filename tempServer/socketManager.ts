import type { Socket } from "socket.io";
import { roomManager } from "./roomManager.js";



export function socketManager(socket: Socket){
    socket.on("init", (socket) => {
        roomManager(socket);

    });

    socket.on("sendGame", () => {
        
    })
}