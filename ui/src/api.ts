import type {
  ApplyResultDto,
  AssignDto,
  AssignResultDto,
  ClassificationExclusionDto,
  ErrorDto,
  ExclusionChangeDto,
  GroupDto,
  HistoryDto,
  MoveItemDto,
  MovePlanDto,
  PlanDto,
  ExportResultDto,
  ClassificationReportDto,
  ClustersDto,
  RenamePlanDto,
  RenameRequestDto,
  RulesetDto,
  ProgressDto,
  RootDto,
  BatchFileDto,
  LastScanDto,
  ScanErrorDto,
  ScanResultDto,
  SelectionDto,
  BookPickDto,
  SettingsDto,
  SimilarReportDto,
  SuggestionFilterDto,
  SuggestionPageDto,
  TagDto,
  TagResultDto,
  SuggestionApplyDto, TemplateApplyDto,
  TopicDto,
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
  /** Asks the running apply/move/rename/undo batch to stop between files; `false` when none runs. */
  batchCancel(): Promise<boolean>;
  onScan(h: ScanHandlers): Promise<() => void>;
  groups(): Promise<GroupDto[]>;
  preview(selections: SelectionDto[]): Promise<PlanDto>;
  apply(selections: SelectionDto[]): Promise<ApplyResultDto>;
  history(): Promise<HistoryDto>;
  /** Files the scan could not open (locked, access denied...), by path, at most `limit`. */
  scanErrors(limit: number): Promise<ScanErrorDto[]>;
  /** Every scan folder the index knows, with its online flag. */
  listRoots(): Promise<RootDto[]>;
  lastScan(): Promise<LastScanDto>;
  /** Forgets an offline folder (index rows only, never files on disk); fails with `root_online` otherwise. */
  forgetRoot(rootId: number): Promise<void>;
  undo(batchId: number): Promise<UndoResultDto>;
  pickFolder(): Promise<string | null>;
  /** Asks where to save a CSV; `null` when the user cancels. */
  pickSaveFile(defaultName: string): Promise<string | null>;
  exportCsv(kind: "books" | "duplicates", dest: string, filter: SuggestionFilterDto | null, overwrite: boolean): Promise<ExportResultDto>;
  markNewReviewed(): Promise<void>;
  similarGroups(): Promise<SimilarReportDto>;
  dismissSimilar(groupId: string): Promise<void>;
  restoreSimilar(groupId: string): Promise<void>;
  batchFiles(batchId: number): Promise<BatchFileDto[]>;
  checkRoot(path: string): Promise<void>;
  settings(): Promise<SettingsDto>;
  saveSettings(s: SettingsDto): Promise<SettingsDto>;
  /** Opens Explorer with the file selected (only files known to the app). */
  reveal(path: string): Promise<void>;
  /** Opens an indexed file with its default Windows application. */
  openFile(path: string): Promise<void>;
  topics(): Promise<TopicDto[]>;
  applyTemplate(): Promise<TemplateApplyDto>;
  applySuggestions(filter: SuggestionFilterDto): Promise<SuggestionApplyDto>;
  undoSuggestions(batchId: number): Promise<number>;
  addTopic(name: string, parentId: number | null): Promise<TopicDto>;
  renameTopic(id: number, name: string): Promise<void>;
  deleteTopic(id: number): Promise<void>;
  assign(request: AssignDto): Promise<AssignResultDto>;
  assignFolder(fileId: number, topicId: number | null): Promise<AssignResultDto>;
  tagFiles(request: TagDto): Promise<TagResultDto>;
  classificationExclusions(): Promise<ClassificationExclusionDto[]>;
  excludeFile(fileId: number): Promise<ExclusionChangeDto>;
  excludeFolder(fileId: number): Promise<ExclusionChangeDto>;
  restoreClassificationExclusion(id: number): Promise<void>;
  suggestions(filter: SuggestionFilterDto): Promise<SuggestionPageDto>;
  /** Every book the filter lists (paging ignored), for "select all". */
  suggestionIds(filter: SuggestionFilterDto): Promise<BookPickDto[]>;
  /** `data:image/png;base64,...` of the first page of a scanned PDF. */
  thumbnail(fileId: number): Promise<string>;
  previewMove(destRoot: string, items: MoveItemDto[]): Promise<MovePlanDto>;
  applyMove(destRoot: string, items: MoveItemDto[]): Promise<ApplyResultDto>;
  clusters(): Promise<ClustersDto>;
  classificationReport(): Promise<ClassificationReportDto>;
  renamePreview(request: RenameRequestDto): Promise<RenamePlanDto>;
  applyRename(request: RenameRequestDto): Promise<ApplyResultDto>;
  rulesets(): Promise<RulesetDto[]>;
  saveRuleset(name: string, rules: RenameRequestDto["rules"]): Promise<RulesetDto>;
  deleteRuleset(id: number): Promise<void>;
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
  const { open, save } = await import("@tauri-apps/plugin-dialog");
  return {
    scanStart: (roots, excludes) => invoke("scan_start", { roots, excludes }),
    scanCancel: () => invoke<boolean>("scan_cancel"),
    batchCancel: () => invoke<boolean>("batch_cancel"),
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
    scanErrors: (limit) => invoke("scan_errors", { limit }),
    listRoots: () => invoke("list_roots"),
    lastScan: () => invoke("last_scan"),
    forgetRoot: (rootId) => invoke("forget_root", { rootId }),
    undo: (batchId) => invoke("undo", { batchId }),
    similarGroups: () => invoke("similar_groups"),
    dismissSimilar: (groupId) => invoke("dismiss_similar", { groupId }),
    restoreSimilar: (groupId) => invoke("restore_similar", { groupId }),
    batchFiles: (batchId) => invoke("batch_files", { batchId }),
    checkRoot: (path) => invoke("check_root", { path }),
    settings: () => invoke("get_settings"),
    saveSettings: (settings) => invoke("save_settings", { settings }),
    reveal: (path) => invoke("reveal", { path }),
    openFile: (path) => invoke("open_file", { path }),
    topics: () => invoke("get_topics"),
    applyTemplate: () => invoke("apply_template"),
    applySuggestions: (filter) => invoke("apply_suggestions", { filter }),
    undoSuggestions: (batchId) => invoke("undo_suggestions", { batchId }),
    addTopic: (name, parentId) => invoke("add_topic", { name, parentId }),
    renameTopic: (id, name) => invoke("rename_topic", { id, name }),
    deleteTopic: (id) => invoke("delete_topic", { id }),
    assign: (request) => invoke("assign", { request }),
    assignFolder: (fileId, topicId) => invoke("assign_folder", { fileId, topicId }),
    tagFiles: (request) => invoke("tag_files", { request }),
    classificationExclusions: () => invoke("classification_exclusions"),
    excludeFile: (fileId) => invoke("exclude_file", { fileId }),
    excludeFolder: (fileId) => invoke("exclude_folder", { fileId }),
    restoreClassificationExclusion: (id) => invoke("restore_classification_exclusion", { id }),
    suggestions: (filter) => invoke("suggestions", { filter }),
    suggestionIds: (filter) => invoke("suggestion_ids", { filter }),
    thumbnail: (fileId) => invoke("thumbnail", { fileId }),
    previewMove: (destRoot, items) => invoke("preview_move", { destRoot, items }),
    applyMove: (destRoot, items) => invoke("apply_move", { destRoot, items }),
    clusters: () => invoke("clusters"),
    classificationReport: () => invoke("classification_report"),
    renamePreview: (request) => invoke("rename_preview", { request }),
    applyRename: (request) => invoke("apply_rename", { request }),
    rulesets: () => invoke("get_rulesets"),
    saveRuleset: (name, rules) => invoke("save_ruleset", { name, rules }),
    deleteRuleset: (id) => invoke("delete_ruleset", { id }),
    pickSaveFile: async (defaultName) => {
      const r = await save({ defaultPath: defaultName, filters: [{ name: "CSV", extensions: ["csv"] }] });
      return typeof r === "string" ? r : null;
    },
    exportCsv: (kind, dest, filter, overwrite) => invoke("export_csv", { kind, dest, filter, overwrite }),
    markNewReviewed: () => invoke("mark_new_reviewed"),
    pickFolder: async () => {
      const r = await open({ directory: true, multiple: false });
      return typeof r === "string" ? r : null;
    },
  };
}
