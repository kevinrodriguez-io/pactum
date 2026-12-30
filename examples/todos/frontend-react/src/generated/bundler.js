
import init from "./todos_contract.js";
export * from "./todos_contract.js";
export { default as init } from "./todos_contract.js";
export const initialized = (async () => {
  const response = await fetch(new URL("./todos_contract_bg.wasm", import.meta.url));
  await init(response);
})();
