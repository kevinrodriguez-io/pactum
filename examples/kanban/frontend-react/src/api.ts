import {
  Endpoint,
  HostFormat,
  decodeCardListViewHost,
  decodeCardViewHost,
  decodeOkViewHost,
  encodeCreateCardBodyHost,
  formatPath,
  routeOf,
  type CardView,
  type CreateCardBody,
} from "./generated/kanban_contract.js";

const API = "http://127.0.0.1:3106";

export async function listCards(): Promise<CardView[]> {
  const { method, path } = routeOf(Endpoint.ListCards);
  const res = await fetch(`${API}${path}`, { method });
  if (!res.ok) throw new Error(await res.text());
  return decodeCardListViewHost(new Uint8Array(await res.arrayBuffer()), HostFormat.Json).cards;
}

export async function createCard(body: CreateCardBody): Promise<CardView> {
  const { method, path } = routeOf(Endpoint.CreateCard);
  const payload = encodeCreateCardBodyHost(body, HostFormat.Json);
  const res = await fetch(`${API}${path}`, {
    method,
    headers: { "content-type": "application/json" },
    body: payload as Uint8Array<ArrayBuffer>,
  });
  if (!res.ok) throw new Error(await res.text());
  return decodeCardViewHost(new Uint8Array(await res.arrayBuffer()), HostFormat.Json);
}

export async function deleteCard(id: bigint): Promise<boolean> {
  const { method } = routeOf(Endpoint.DeleteCard);
  const path = formatPath(Endpoint.DeleteCard, [id.toString()]);
  const res = await fetch(`${API}${path}`, { method });
  if (!res.ok) throw new Error(await res.text());
  return decodeOkViewHost(new Uint8Array(await res.arrayBuffer()), HostFormat.Json).ok;
}
