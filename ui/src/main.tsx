import { bootApp } from "./boot";
import { createTauriApi, hasTauri } from "./api";
import { createMockApi } from "./mockApi";
import "./styles.css";

void bootApp(document.getElementById("root")!, async () => (hasTauri() ? await createTauriApi() : createMockApi()));
