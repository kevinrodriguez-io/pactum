import {
  Endpoint,
  HostFormat,
  decodeGroupListViewHost,
  routeOf,
  type GroupView,
} from "./generated/group_chat_contract";

const http = "http://127.0.0.1:3103";

export async function loadGroups(): Promise<GroupView[]> {
  const { method, path } = routeOf(Endpoint.ListGroups);
  const response = await fetch(`${http}${path}`, { method });
  if (!response.ok) throw new Error(await response.text());
  return decodeGroupListViewHost(new Uint8Array(await response.arrayBuffer()), HostFormat.Json).groups;
}
