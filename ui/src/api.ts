import type {
  ApplyResultDto,
  ErrorDto,
  GroupDto,
  HistoryDto,
  PlanDto,
  ProgressDto,
  ScanResultDto,
  SelectionDto,
  SettingsDto,
  SimilarReportDto,
  UndoResultDto,
} from "./types";

export interface ScanHandlers {
  onProgress: (p: ProgressDto) => void;
  onFinished: (r: ScanResultDto) => void;
  onFailed: (e: ErrorDto) => void;
}

/** Everything the UI needs from the backend. The Tauri implementation and the fakes in tests
 *  and the browser preview all satisfy this interface. */
export interface Api {
  scanStart(roots: string[], excludes: string[]): Promise<void>;
  scanCancel(): Promise<boolean>;
  onScan(h: ScanHandlers): Promise<() => void>;
  groups(): Promise<GroupDto[]>;
  preview(selections: SelectionDto[]): Promise<PlanDto>;
  apply(selections: SelectionDto[]): Promise<ApplyResultDto>;
  history(): Promise<HistoryDto>;
  undo(batchId: number): Promise<UndoResultDto>;
  pickFolder(): Promise<string | null>;
  similarGroups(): Promise<SimilarReportDto>;
  dismissSimilar(groupId: string): Promise<void>;
  settings(): Promise<SettingsDto>;
  saveSettings(s: SettingsDto): Promise<SettingsDto>;
  /** Opens Explorer with the file selected (only files known to the app). */
  reveal(path: string): Promise<void>;
}

export function isErrorDto(e: unknown): e is ErrorDto {
  return typeof e === "object" && e !== null && "code" in e && "message" in e;
}

export function hasTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function createTauriApi(): Promise<Api> {
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const { open } = await import("@tauri-apps/plugin-dialog");
  return {
    scanStart: (roots, excludes) => invoke("scan_start", { roots, excludes }),
    scanCancel: () => invoke<boolean>("scan_cancel"),
    onScan: async (h) => {
      const offs = await Promise.all([
        listen<ProgressDto>("scan-progress", (e) => h.onProgress(e.payload)),
        listen<ScanResultDto>("scan-finished", (e) => h.onFinished(e.payload)),
        listen<ErrorDto>("scan-failed", (e) => h.onFailed(e.payload)),
      ]);
      return () => offs.forEach((off) => off());
    },
    groups: () => invoke("groups"),
    preview: (selections) => invoke("preview", { selections }),
    apply: (selections) => invoke("apply", { selections }),
    history: () => invoke("history"),
    undo: (batchId) => invoke("undo", { batchId }),
    similarGroups: () => invoke("similar_groups"),
    dismissSimilar: (groupId) => invoke("dismiss_similar", { groupId }),
    settings: () => invoke("get_settings"),
    saveSettings: (settings) => invoke("save_settings", { settings }),
    reveal: (path) => invoke("reveal", { path }),
    pickFolder: async () => {
      const r = await open({ directory: true, multiple: false });
      return typeof r === "string" ? r : null;
    },
  };
}
