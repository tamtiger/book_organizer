import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import type { Api } from "./api";
import { S } from "./strings";

/** Starts the app; if the backend cannot be reached, shows a message instead of a blank window. */
export async function bootApp(root: HTMLElement, load: () => Promise<Api>) {
  try {
    const api = await load();
    ReactDOM.createRoot(root).render(
      <React.StrictMode>
        <App api={api} />
      </React.StrictMode>,
    );
  } catch {
    root.textContent = S.errors.boot;
    root.setAttribute("role", "alert");
  }
}
