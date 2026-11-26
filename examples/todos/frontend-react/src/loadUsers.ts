import { HostFormat, decodeUserListViewHost, type UserView } from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function loadUsers(): Promise<UserView[]> {
  const response = await fetch(`${api}/api/users`);
  if (!response.ok) throw new Error(await response.text());
  return decodeUserListViewHost(await response.arrayBuffer(), HostFormat.Json).users;
}
