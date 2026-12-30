import {
  Endpoint,
  HostFormat,
  decodeTodoListViewHost,
  formatPath,
  routeOf,
  type TodoView,
} from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function loadTodos(userId: bigint): Promise<TodoView[]> {
  const { method } = routeOf(Endpoint.ListTodos);
  const path = formatPath(Endpoint.ListTodos, [userId.toString()]);
  const response = await fetch(`${api}${path}`, { method });
  if (!response.ok) throw new Error(await response.text());
  return decodeTodoListViewHost(new Uint8Array(await response.arrayBuffer()), HostFormat.Json).todos;
}
