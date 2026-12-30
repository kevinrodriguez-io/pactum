import {
  Endpoint,
  HostFormat,
  decodeUserListViewHost,
  routeOf,
  type UserView,
} from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function loadUsers(): Promise<UserView[]> {
  const { method, path } = routeOf(Endpoint.ListUsers);
  const response = await fetch(`${api}${path}`, { method });
  if (!response.ok) throw new Error(await response.text());
  return decodeUserListViewHost(new Uint8Array(await response.arrayBuffer()), HostFormat.Json).users;
}
