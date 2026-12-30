
import init from "./group_chat_contract.js";
export * from "./group_chat_contract.js";
export { default as init } from "./group_chat_contract.js";
export const initialized = (async () => {
  const response = await fetch(new URL("./group_chat_contract_bg.wasm", import.meta.url));
  await init(response);
})();
