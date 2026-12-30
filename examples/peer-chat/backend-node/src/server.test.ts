import { spawn, type ChildProcess } from "node:child_process";
import { WebSocket } from "ws";
import { contract } from "./contract.js";

const port = 3191;
const child: ChildProcess = spawn("tsx", ["src/server.ts"], {
  cwd: new URL("..", import.meta.url),
  env: { ...process.env, PORT: String(port), SQLITE_PATH: ":memory:" },
  stdio: "inherit",
});

function wait(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function connect() {
  return new Promise<WebSocket>((resolve, reject) => {
    const socket = new WebSocket(`ws://127.0.0.1:${port}`);
    socket.on("open", () => resolve(socket));
    socket.on("error", reject);
  });
}

function once(socket: WebSocket): Promise<Record<string, unknown>> {
  return new Promise((resolve) => {
    socket.once("message", (data) => resolve(JSON.parse(data.toString()) as Record<string, unknown>));
  });
}

try {
  await contract.initialized;
  await wait(400);
  const ada = await connect();
  const bea = await connect();
  ada.send(JSON.stringify({ command: "identify", handle: "Ada" }));
  bea.send(JSON.stringify({ command: "identify", handle: "bea" }));
  const adaReady = await once(ada);
  const beaReady = await once(bea);
  if (adaReady.handle !== "ada" || beaReady.handle !== "bea") {
    throw new Error(`handles were not normalized: ${String(adaReady.handle)} ${String(beaReady.handle)}`);
  }
  ada.send(JSON.stringify({ command: "sendMessage", toPeer: "bea", body: "  hi  ", clientId: "c1" }));
  const ack = await once(ada);
  const event = await once(bea);
  if (!ack.messageId || event.body !== "hi") {
    throw new Error(`unexpected frames ${JSON.stringify(ack)} ${JSON.stringify(event)}`);
  }
  ada.send(JSON.stringify({ command: "sendMessage", toPeer: "bea", body: "", clientId: "bad" }));
  const refused = await once(ada);
  if (refused.frame !== "error") throw new Error("empty body should fail in Rust");
  ada.send(JSON.stringify({ command: "sendMessage", toPeer: "ada", body: "hi me", clientId: "self-dm" }));
  const selfDm = await once(ada);
  if (selfDm.frame !== "error" || !String(selfDm.reason).includes("SELF_MESSAGE")) {
    throw new Error(`self-DM should fail with SELF_MESSAGE: ${JSON.stringify(selfDm)}`);
  }
  const mentions = contract.extractMentions("Hey @Ada and @bea, cc @ada!");
  if (mentions.join(",") !== "ada,bea") {
    throw new Error(`unexpected mentions: ${JSON.stringify(mentions)}`);
  }
  console.log("peer-chat live test ok");
} finally {
  child.kill("SIGTERM");
}
