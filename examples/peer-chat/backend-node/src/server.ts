import { DatabaseSync } from "node:sqlite";
import express from "express";
import { WebSocketServer } from "ws";
import type { Chat } from "./chat.js";
import { contract } from "./contract.js";
import { catalog } from "./handlers/catalog.js";
import { onCommand } from "./handlers/onCommand.js";

await contract.initialized;

const db = new DatabaseSync(process.env.SQLITE_PATH ?? ":memory:");
db.exec(`
  CREATE TABLE IF NOT EXISTS messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    from_peer TEXT NOT NULL,
    to_peer TEXT NOT NULL,
    body TEXT NOT NULL
  );
`);

const chat: Chat = { db, peers: new Map() };
const app = express();
app.get("/api/catalog", catalog);

const port = Number(process.env.PORT ?? 3101);
const server = app.listen(port, "127.0.0.1");
const sockets = new WebSocketServer({ server });

sockets.on("connection", (socket) => {
  let handle = "";
  socket.on("message", (data) => {
    handle = onCommand(chat, socket, handle, data);
  });
  socket.on("close", () => {
    if (handle && chat.peers.get(handle) === socket) chat.peers.delete(handle);
  });
});

console.log(`peer-chat node on ${port}`);
