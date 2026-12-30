import {
  Endpoint,
  HostFormat,
  encodeCreateUserBodyClientHost,
  routeOf,
  type CreateUserBody,
} from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function addUser(body: CreateUserBody): Promise<void> {
  const { method, path } = routeOf(Endpoint.CreateUser);
  const payload = encodeCreateUserBodyClientHost(body, HostFormat.Json);
  const response = await fetch(`${api}${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: payload as Uint8Array<ArrayBuffer>,
  });
  if (!response.ok) throw new Error(await response.text());
}
