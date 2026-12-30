import http from "node:http";
import { DatabaseSync } from "node:sqlite";
import * as contract from "../frontend-react/src/generated/bookmarks_contract_node.js";

await contract.initialized;

const db = new DatabaseSync(process.env.SQLITE_PATH ?? ":memory:");
db.exec(`
  CREATE TABLE IF NOT EXISTS bookmarks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    url TEXT NOT NULL,
    title TEXT NOT NULL,
    tags_json TEXT NOT NULL,
    rating INTEGER NOT NULL
  );
`);

const listRoute = contract.routeOf(contract.Endpoint.ListBookmarks);
const createRoute = contract.routeOf(contract.Endpoint.CreateBookmark);

function writeJson(res, status, body) {
  res.writeHead(status, {
    "content-type": "application/json",
    "access-control-allow-origin": "*",
    "access-control-allow-methods": "GET, POST, OPTIONS",
    "access-control-allow-headers": "content-type",
  });
  res.end(body);
}

async function readBody(req) {
  const chunks = [];
  for await (const chunk of req) {
    chunks.push(typeof chunk === "string" ? Buffer.from(chunk) : chunk);
  }
  return chunks.length === 1 ? chunks[0] : Buffer.concat(chunks);
}

const server = http.createServer((req, res) => {
  handleRequest(req, res).catch((err) => {
    const encoded = contract.encodeErrorViewHost(
      { code: "INTERNAL_ERROR", reason: err instanceof Error ? err.message : String(err) },
      contract.HostFormat.Json,
    );
    writeJson(res, 500, encoded);
  });
});

async function handleRequest(req, res) {
  const method = req.method ?? "GET";
  const path = new URL(req.url ?? "/", "http://127.0.0.1").pathname;

  if (method === "OPTIONS") {
    res.writeHead(204, {
      "access-control-allow-origin": "*",
      "access-control-allow-methods": "GET, POST, OPTIONS",
      "access-control-allow-headers": "content-type",
    });
    res.end();
    return;
  }

  if (method === "GET" && path === "/openapi.json") {
    writeJson(res, 200, contract.contractOpenapiJsonHost());
    return;
  }

  if (method === listRoute.method && path === listRoute.path) {
    const rows = db
      .prepare("SELECT id, url, title, tags_json, rating FROM bookmarks ORDER BY id DESC")
      .all();
    const bookmarks = rows.map((row) => ({
      id: BigInt(row.id),
      url: String(row.url),
      title: String(row.title),
      tags: JSON.parse(String(row.tags_json)),
      rating: Number(row.rating),
    }));
    const encoded = contract.encodeBookmarkListViewHost(
      { bookmarks },
      contract.HostFormat.Json,
    );
    writeJson(res, listRoute.status, encoded);
    return;
  }

  if (method === createRoute.method && path === createRoute.path) {
    const raw = await readBody(req);
    let body;
    try {
      body = contract.decodeCreateBookmarkBodyHost(raw, contract.HostFormat.Json);
    } catch (err) {
      if (err instanceof contract.PactumBindErrorException) {
        const value = err.value;
        if (value.tag === "Invalid") {
          const encoded = contract.encodeErrorViewHost(
            { code: value.code, reason: value.reason },
            contract.HostFormat.Json,
          );
          writeJson(res, 422, encoded);
          return;
        }
        const encoded = contract.encodeErrorViewHost(
          { code: value.tag.toUpperCase(), reason: value.reason },
          contract.HostFormat.Json,
        );
        writeJson(res, 400, encoded);
        return;
      }
      throw err;
    }

    const result = db
      .prepare("INSERT INTO bookmarks (url, title, tags_json, rating) VALUES (?, ?, ?, ?)")
      .run(body.url, body.title, JSON.stringify(body.tags), body.rating);

    const encoded = contract.encodeBookmarkViewHost(
      {
        id: BigInt(result.lastInsertRowid),
        url: body.url,
        title: body.title,
        tags: body.tags,
        rating: body.rating,
      },
      contract.HostFormat.Json,
    );
    writeJson(res, createRoute.status, encoded);
    return;
  }

  const notFound = contract.encodeErrorViewHost(
    { code: "NOT_FOUND", reason: `no route for ${method} ${path}` },
    contract.HostFormat.Json,
  );
  writeJson(res, 404, notFound);
}

const port = Number(process.env.PORT ?? 3104);
server.listen(port, "127.0.0.1", () => {
  console.log(`bookmarks node on ${port}`);
});
