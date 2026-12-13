import React from "react";
import ReactDOM from "react-dom/client";
import { App } from "./App";
import { createTauriApi, hasTauri } from "./api";
import { createMockApi } from "./mockApi";
import "./styles.css";

async function boot() {
  const api = hasTauri() ? await createTauriApi() : createMockApi();
  ReactDOM.createRoot(document.getElementById("root")!).render(
    <React.StrictMode>
      <App api={api} />
    </React.StrictMode>,
  );
}

void boot();
