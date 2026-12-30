
import init from "./bookmarks_contract.js";
export * from "./bookmarks_contract.js";
export { default as init } from "./bookmarks_contract.js";
export const initialized = (async () => {
  const response = await fetch(new URL("./bookmarks_contract_bg.wasm", import.meta.url));
  await init(response);
})();
