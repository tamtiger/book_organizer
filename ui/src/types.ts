// Mirrors crates/core/src/service.rs (camelCase JSON). Keep in step with
// crates/core/tests/contract.rs.

export interface ErrorDto {
  code: string;
  message: string;
}

export type ScanPhase = "scanning" | "hashing" | "reading" | "done" | "cancelled";

export interface ProgressDto {
  phase: ScanPhase;
  filesSeen: number;
  filesHashed: number;
  errors: number;
  /** Progress of the current phase; `total` is 0 when unknown. */
  done: number;
  total: number;
}

export interface ScanResultDto {
  status: "completed" | "cancelled";
  filesSeen: number;
  errors: number;
  reparse: number;
  cloudOnly: number;
  headTailHashed: number;
  fullHashed: number;
  metadataRead: number;
  scanPdfs: number;
  /** Requested folders that could not be reached and were skipped. */
  offlineRoots: string[];
  /** Project folders automatically skipped during the scan walk. */
  skippedProjectDirs: number;
}

/** A file the scan could not open. */
/** A scan folder known to the index. */
/** What the last completed scan covered; empty before the first one. */
export interface LastScanDto {
  roots: string[];
  excludes: string[];
}

export interface BatchFileDto {
  from: string;
  /** Null for a file sent to the Recycle Bin. */
  to: string | null;
  state: string;
}

export interface RootDto {
  id: number;
  path: string;
  /** False when the folder could not be reached at the last check. */
  online: boolean;
}

export interface ScanErrorDto {
  path: string;
  /** `locked`, `access_denied`, `unreadable` or `vanished`. */
  reason: string;
}

export interface MemberDto {
  id: number;
  path: string;
  size: number;
  mtimeSecs: number;
  volumeId: string | null;
  /** Lower-case extension without the dot. */
  ext: string;
}

export interface KeepDetailDto {
  memberId: number;
  rank: number;
  /** Positive criteria that apply to this copy. */
  factors: string[];
  /** Short Vietnamese explanation shown under the group header. */
  summary: string;
}

export interface GroupDto {
  id: string;
  size: number;
  members: MemberDto[];
  keepIndex: number;
  keepReason: string;
  keepDetails: KeepDetailDto[];
  reclaimableByVolume: Record<string, number>;
  reclaimableBytes: number;
  nameWarning: boolean;
}

export interface SelectionDto {
  groupId: string;
  deleteIds: number[];
}

export interface PlanOpDto {
  id: number;
  path: string;
  size: number;
  groupId: string;
  status: "planned" | "blocked";
  blockReason: string | null;
}

export interface PlanDto {
  ops: PlanOpDto[];
  plannedCount: number;
  blockedCount: number;
  reclaimableBytes: number;
}

export interface ApplyResultDto {
  batchId: number;
  done: number;
  skipped: number;
  failed: number;
  blocked: number;
  cancelled: boolean;
}

export interface UndoResultDto {
  batchId: number;
  restored: number;
  skipped: number;
}

export interface BatchDto {
  id: number;
  createdAtSecs: number;
  /** `done`, `done_with_issues` (some ops done, some failed/skipped/blocked; undoable), `nothing_done` (no op done; not undoable), `applying`, `interrupted` (left by a crash), `cancelled` (stopped by the user, undoable), `undone`, `partially_undone`. */
  status: string;
  /** `delete` or `move`. */
  kind: "delete" | "move" | "rename";
  total: number;
  counts: Record<string, number>;
}

export interface HistoryDto {
  batches: BatchDto[];
}

export type SimilarKind = "version" | "format" | "size" | "name";

export interface SimilarGroupDto {
  id: string;
  kind: SimilarKind;
  score: number;
  reason: string;
  members: MemberDto[];
  keepIndex: number;
  keepReason: string;
  /** True for version/format groups: the default is to keep every member. */
  keepAll: boolean;
}

export interface SimilarReportDto {
  groups: SimilarGroupDto[];
  dismissed: SimilarGroupDto[];
  comparisons: number;
  skippedBlocks: number;
  skippedFiles: number;
}

export interface SettingsDto {
  preferredRoots: string[];
  formatOrder: string[];
  nameThreshold: number;
  sizePct: number;
  maxBlock: number;
  thresholdHigh: number;
  thresholdLow: number;
  destRoot: string;
  /** Minutes between automatic re-scans; 0 = off. */
  watchMinutes: number;
  /** Extensions the scan indexes (lower case, no dot). */
  scanExtensions: string[];
  /** Folder names treated as not yet categorised when choosing which copy to keep. */
  uncategorizedFolders: string[];
  /** Prefer file names carrying a scan marker when choosing which copy to keep. */
  preferScanNames: boolean;
  /** Automatically skip directories that look like programming projects while scanning. */
  skipProjectFolders: boolean;
  /** Extra folder names always skipped as project folders. */
  projectFolders: string[];
}

export interface TopicDto {
  id: number;
  name: string;
  parentId: number | null;
  keywords: string[];
  position: number;
}

export type SuggestionLevel = "assigned" | "high" | "medium" | "low";

export interface ReasonDto {
  signal: string;
  text: string;
}

export interface SuggestionDto {
  fileId: number;
  path: string;
  title: string | null;
  author: string | null;
  year: number | null;
  isScan: boolean;
  isNew: boolean;
  topicId: number | null;
  tagIds: number[];
  confidence: number;
  level: SuggestionLevel;
  assigned: boolean;
  /** Who assigned an assigned book: the user, or a bulk acceptance of suggestions. */
  source: "manual" | "auto" | null;
  reasons: ReasonDto[];
}

export interface TagDto {
  fileIds: number[];
  topicId: number;
  add: boolean;
}

export interface TagResultDto {
  updated: number;
}

export interface TemplateApplyDto {
  topics: TopicDto[];
  createdTopics: number;
}

export interface SuggestionApplyDto {
  /** Pass it to `undoSuggestions` to take exactly this acceptance back. */
  batchId: number;
  assigned: number;
  tagged: number;
}

export interface ClassificationExclusionDto {
  id: number;
  path: string;
  kind: "file" | "folder";
  createdAt: string;
}

export interface ExclusionChangeDto {
  id: number;
  path: string;
  kind: "file" | "folder";
  added: boolean;
  hiddenFiles: number;
}

export interface SuggestionFilterDto {
  level?: SuggestionLevel | null;
  topicId?: number | null;
  onlyScans?: boolean;
  onlyNew?: boolean;
  query?: string | null;
  limit?: number;
  offset?: number;
}

export interface LevelCountsDto {
  high: number;
  medium: number;
  low: number;
  assigned: number;
}

export interface BookPickDto {
  fileId: number;
  topicId: number | null;
}

export interface SuggestionPageDto {
  total: number;
  counts: LevelCountsDto;
  topicCounts: Record<string, number>;
  newCount: number;
  items: SuggestionDto[];
}

export interface ExportResultDto {
  rows: number;
}

export interface AssignDto {
  fileIds: number[];
  /** `null` clears the assignment. */
  topicId: number | null;
  remember?: "author" | "folder" | null;
}

export interface AssignResultDto {
  assigned: number;
  rulesAdded: number;
}

export interface MoveItemDto {
  fileId: number;
  topicId: number;
}

export interface MoveOpDto {
  fileId: number;
  from: string;
  to: string;
  size: number;
  renamed: boolean;
  crossVolume: boolean;
  status: "planned" | "blocked";
  reason: string | null;
}

export interface MovePlanDto {
  ops: MoveOpDto[];
  plannedCount: number;
  blockedCount: number;
  renamedCount: number;
  crossVolumeCount: number;
  totalBytes: number;
}

export interface ClusterDto {
  id: number;
  keywords: string[];
  size: number;
  samples: string[];
  fileIds: number[];
}

export interface ClustersDto {
  clusters: ClusterDto[];
  considered: number;
  skipped: number;
}

export interface LevelAccuracyDto {
  n: number;
  correct: number;
}

export interface ClassificationReportDto {
  labelled: number;
  topicsWithExamples: number;
  predicted: number;
  correct: number;
  accuracy: number | null;
  coverage: number | null;
  byLevel: Record<string, LevelAccuracyDto>;
}

export type CaseMode = "lower" | "upper" | "title" | "sentence";

export type RenameRule =
  | { type: "cleanup"; underscores_to_spaces: boolean; strip_copy_markers: boolean; strip_brackets: boolean; collapse_spaces: boolean; trim: boolean }
  | { type: "case"; mode: CaseMode }
  | { type: "find_replace"; find: string; replace: string; regex: boolean; case_sensitive: boolean }
  | { type: "template"; pattern: string }
  | { type: "numbering"; start: number; step: number; width: number; position: "prefix" | "suffix"; separator: string };

export interface RenameRequestDto {
  fileIds: number[];
  rules: RenameRule[];
  /** Files left out of the apply; numbering still counts them so names match the preview. */
  excludeIds?: number[];
}

export interface RenameRowDto {
  fileId: number;
  path: string;
  oldName: string;
  newName: string;
  status: "changed" | "unchanged" | "missing_data" | "blocked";
  reason: string | null;
  suffixed: boolean;
  /** The new name was cut short to fit the path length limit. */
  truncated: boolean;
  /** `junk_title` or `unrelated` when the new name should be checked before it is used. */
  doubt: string | null;
}

export interface RenamePlanDto {
  rows: RenameRowDto[];
  changedCount: number;
  unchangedCount: number;
  missingCount: number;
  blockedCount: number;
  suffixedCount: number;
}

export interface RulesetDto {
  id: number;
  name: string;
  rules: RenameRule[];
}
