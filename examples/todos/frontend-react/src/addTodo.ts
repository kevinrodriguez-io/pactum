import { HostFormat, encodeCreateTodoBodyHost, type CreateTodoBody } from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function addTodo(userId: bigint, body: CreateTodoBody): Promise<void> {
  const response = await fetch(`${api}/api/users/${userId.toString()}/todos`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: encodeCreateTodoBodyHost(body, HostFormat.Json),
  });
  if (!response.ok) throw new Error(await response.text());
}
