import type { Socket } from "socket.io";
import  { PLAYERWAITLIST, ROOMLIST } from "./index.js";
import type { Room } from "./interfaces.js";
import { ioServer } from "./index.js";

export function roomManager(socket: Socket){
    if (PLAYERWAITLIST.length == 0){
        PLAYERWAITLIST.push(socket);
    }else{
        const temp = PLAYERWAITLIST.pop();
        if(!temp){
            console.log("temp socket error in roomManager");
            return;
        }
        const roomCode = generateRoomCode();
        if(roomCode.length != 6){
            console.log("roomCode not 6 chars long");
            return;
        }
        socket.join(roomCode);
        temp.join(roomCode);
        const tempRoom : Room = {
            player1: temp,
            player2: socket,
            roomId: roomCode
        }
        ROOMLIST.set(roomCode, tempRoom);
        ioServer.to(roomCode).emit("both joined room", roomCode); //this is bad code fix this
    }
}

function generateRoomCode(){
    let roomCode = "";
    const characters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789';

    do{
        for(let i = 0; i < 6; i++){
            roomCode += characters.charAt(Math.floor(Math.random() * characters.length));
        }
    }while(ROOMLIST.get(roomCode) !== undefined);
    return roomCode;
}