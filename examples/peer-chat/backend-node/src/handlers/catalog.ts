import type { Request, Response } from "express";
import { contract } from "../contract.js";

export function catalog(_request: Request, response: Response) {
  response.type("json").send(contract.peerCommandCatalog());
}
