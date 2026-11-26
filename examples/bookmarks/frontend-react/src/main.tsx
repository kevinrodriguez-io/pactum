import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.js";
import { uniffiInitAsync } from "./generated/index.js";

const root = document.getElementById("root");
if (!root) {
  throw new Error("root element is missing");
}

uniffiInitAsync(new URL("./generated/bookmarks_contract.wasm", import.meta.url)).then(() => {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
});
