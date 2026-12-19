import { bootApp } from "./boot";
import { createTauriApi, hasTauri } from "./api";
import { createMockApi } from "./mockApi";
import { applyTheme, readPref } from "./theme";
import "./styles.css";

applyTheme(readPref());

void bootApp(document.getElementById("root")!, async () => (hasTauri() ? await createTauriApi() : createMockApi()));
