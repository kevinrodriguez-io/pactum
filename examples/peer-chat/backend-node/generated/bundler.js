
import init from "./peer_chat_contract.js";
export * from "./peer_chat_contract.js";
export { default as init } from "./peer_chat_contract.js";
export const initialized = (async () => {
  const response = await fetch(new URL("./peer_chat_contract_bg.wasm", import.meta.url));
  await init(response);
})();
