import {createServer} from 'http';
import express from 'express';
import {Server} from "socket.io";
import type { Socket } from 'socket.io';
import { socketManager } from './socketManager.js';
import type { Room } from './interfaces.js';

const port = process.env.PORT || "8080";

const app = express();
const httpServer = createServer(app);
export const ioServer = new Server(httpServer);

// Global pending array and room array
export const PLAYERWAITLIST : Socket[] = [];
export const ROOMLIST : Map<string, Room> = new Map;

ioServer.on("connection", (socket: Socket) => {
    socketManager(socket);
});

app.listen(port, () =>{
    console.log("normal server listening on" + port);
});

