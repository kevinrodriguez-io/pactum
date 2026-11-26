import { HostFormat, decodeTodoListViewHost, type TodoView } from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function loadTodos(userId: bigint): Promise<TodoView[]> {
  const response = await fetch(`${api}/api/users/${userId.toString()}/todos`);
  if (!response.ok) throw new Error(await response.text());
  return decodeTodoListViewHost(await response.arrayBuffer(), HostFormat.Json).todos;
}
