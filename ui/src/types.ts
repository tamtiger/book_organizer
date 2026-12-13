// Mirrors crates/core/src/service.rs (camelCase JSON). Keep in step with
// crates/core/tests/contract.rs.

export interface ErrorDto {
  code: string;
  message: string;
}

export type ScanPhase = "scanning" | "hashing" | "done" | "cancelled";

export interface ProgressDto {
  phase: ScanPhase;
  filesSeen: number;
  filesHashed: number;
  errors: number;
}

export interface ScanResultDto {
  status: "completed" | "cancelled";
  filesSeen: number;
  errors: number;
  reparse: number;
  cloudOnly: number;
  headTailHashed: number;
  fullHashed: number;
}

export interface MemberDto {
  id: number;
  path: string;
  size: number;
  mtimeSecs: number;
  volumeId: string | null;
}

export interface GroupDto {
  id: string;
  size: number;
  members: MemberDto[];
  keepIndex: number;
  keepReason: string;
  reclaimableByVolume: Record<string, number>;
  reclaimableBytes: number;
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
  status: string;
  total: number;
  counts: Record<string, number>;
}

export interface HistoryDto {
  batches: BatchDto[];
}
