
import init from "./kanban_contract.js";
export * from "./kanban_contract.js";
export { default as init } from "./kanban_contract.js";
export const initialized = (async () => {
  const response = await fetch(new URL("./kanban_contract_bg.wasm", import.meta.url));
  await init(response);
})();
