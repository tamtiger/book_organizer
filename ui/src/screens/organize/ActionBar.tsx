import { useState } from "react";
import { S } from "../../strings";
import type { TopicDto } from "../../types";
import { topicOptions } from "./topics";

interface Props {
  topics: TopicDto[];
  selectedCount: number;
  total: number;
  onSelectAll: () => void;
  onClearSelection: () => void;
  onAssign: (topicId: number, remember: "author" | "folder" | null) => void;
  onAssignFolder: (topicId: number) => void;
  onUnassign: () => void;
  onTag: (topicId: number) => void;
}

/** What can be done with the ticked books. */
export function ActionBar(p: Props) {
  const [target, setTarget] = useState<number | "">("");
  const [remember, setRemember] = useState<"" | "author" | "folder">("");
  const [tag, setTag] = useState<number | "">("");
  const none = p.selectedCount === 0;
  return (
    <div className="bar">
      <span>{S.organize.selectedCount(p.selectedCount)}</span>
      <button onClick={p.onSelectAll} disabled={p.total === 0}>
        {S.organize.selectAll(p.total)}
      </button>
      <button onClick={p.onClearSelection} disabled={none}>
        {S.organize.clearSelection}
      </button>
      <select aria-label={S.organize.assignTo} value={target} onChange={(e) => setTarget(e.target.value === "" ? "" : Number(e.target.value))}>
        <option value="">{S.organize.choose}</option>
        {topicOptions(p.topics)}
      </select>
      <select aria-label={S.organize.remember} value={remember} onChange={(e) => setRemember(e.target.value as "" | "author" | "folder")}>
        <option value="">{S.organize.rememberNone}</option>
        <option value="author">{S.organize.rememberAuthor}</option>
        <option value="folder">{S.organize.rememberFolder}</option>
      </select>
      <button className="primary" disabled={none || target === ""} onClick={() => target !== "" && p.onAssign(target, remember === "" ? null : remember)}>
        {S.organize.assign}
      </button>
      <button disabled={none || target === ""} onClick={() => target !== "" && p.onAssignFolder(target)}>
        {S.organize.assignFolder}
      </button>
      <button disabled={none} onClick={p.onUnassign}>
        {S.organize.clear}
      </button>
      <select aria-label={S.organize.tagTo} value={tag} onChange={(e) => setTag(e.target.value === "" ? "" : Number(e.target.value))}>
        <option value="">{S.organize.choose}</option>
        {topicOptions(p.topics)}
      </select>
      <button disabled={none || tag === ""} onClick={() => tag !== "" && p.onTag(tag)}>
        {S.organize.tagAdd}
      </button>
    </div>
  );
}
