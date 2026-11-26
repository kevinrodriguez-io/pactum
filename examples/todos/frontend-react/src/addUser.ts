import { HostFormat, encodeCreateUserBodyHost, type CreateUserBody } from "./generated/todos_contract";

const api = "http://127.0.0.1:3102";

export async function addUser(body: CreateUserBody): Promise<void> {
  const response = await fetch(`${api}/api/users`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: encodeCreateUserBodyHost(body, HostFormat.Json),
  });
  if (!response.ok) throw new Error(await response.text());
}
