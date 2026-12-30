import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.js";
import init from "./generated/kanban_contract.js";

const root = document.getElementById("root");
if (!root) {
  throw new Error("root element is missing");
}

fetch(new URL("./generated/kanban_contract_bg.wasm", import.meta.url))
  .then((response) => init(response))
  .then(() => {
    createRoot(root).render(
      <StrictMode>
        <App />
      </StrictMode>,
    );
  });
