import {
  Endpoint,
  HostFormat,
  encodeCreateTodoBodyHost,
  formatPath,
  routeOf,
  type CreateTodoBody,
} from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function addTodo(userId: bigint, body: CreateTodoBody): Promise<void> {
  const { method } = routeOf(Endpoint.CreateTodo);
  const path = formatPath(Endpoint.CreateTodo, [userId.toString()]);
  const payload = encodeCreateTodoBodyHost(body, HostFormat.Json);
  const response = await fetch(`${api}${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: payload as Uint8Array<ArrayBuffer>,
  });
  if (!response.ok) throw new Error(await response.text());
}
