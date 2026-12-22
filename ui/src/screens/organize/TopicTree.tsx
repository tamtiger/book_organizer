import { useState } from "react";
import { S } from "../../strings";
import type { ClassificationExclusionDto, TopicDto } from "../../types";
import { childrenOf, isFictionGroup } from "./topics";

interface Props {
  topics: TopicDto[] | null;
  counts: Record<string, number>;
  selected: number | null;
  onSelect: (id: number | null) => void;
  onRename: (t: TopicDto) => void;
  onRemove: (t: TopicDto) => void;
  onTemplate: () => void;
  /** Resolves to true when the topic was added. */
  onAdd: (name: string) => Promise<boolean>;
  addError: string | null;
  onTyping: () => void;
  exclusions: ClassificationExclusionDto[];
  onRestore: (id: number) => void;
}

export function TopicTree(p: Props) {
  const [name, setName] = useState("");
  const topics = p.topics ?? [];
  const add = async () => {
    if (name.trim() && (await p.onAdd(name))) setName("");
  };
  const item = (t: TopicDto, child: boolean) => (
    <li key={t.id} className={child ? "topic-child" : undefined}>
      <button aria-pressed={p.selected === t.id} onClick={() => p.onSelect(t.id)}>
        {t.name} ({p.counts[String(t.id)] ?? 0})
      </button>
      <button className="topic-action" aria-label={`${S.organize.rename} ${t.name}`} title={S.organize.rename} onClick={() => p.onRename(t)}>
        ✎
      </button>
      <button className="topic-action" aria-label={`${S.organize.remove} ${t.name}`} title={S.organize.remove} onClick={() => p.onRemove(t)}>
        ×
      </button>
    </li>
  );
  return (
    <aside aria-label={S.organize.topics}>
      <h3>{S.organize.topics}</h3>
      {p.topics !== null && topics.length === 0 && <p className="note">{S.organize.noTopics}</p>}
      <button className={p.topics !== null && topics.length === 0 ? "primary" : ""} onClick={p.onTemplate}>
        {S.organize.template}
      </button>
      <ul className="topics">
        <li>
          <button aria-pressed={p.selected === null} onClick={() => p.onSelect(null)}>
            {S.organize.allTopics}
          </button>
        </li>
        {topics
          .filter((t) => t.parentId === null)
          .flatMap((t) => {
            const kids = childrenOf(topics, t.id);
            if (isFictionGroup(topics, t)) {
              return [
                <li key={t.id} className="topic-group">
                  <span className="note">
                    <strong>{t.name}</strong>
                  </span>
                  <ul>{kids.map((k) => item(k, false))}</ul>
                </li>,
              ];
            }
            return [item(t, false), ...kids.map((k) => item(k, true))];
          })}
      </ul>
      <div className="field">
        <div className="row">
          <input
            aria-label={S.organize.topicName}
            placeholder={S.organize.topicName}
            value={name}
            onChange={(e) => {
              setName(e.target.value);
              p.onTyping();
            }}
            onKeyDown={(e) => e.key === "Enter" && void add()}
          />
          <button onClick={() => void add()}>{S.organize.addTopic}</button>
        </div>
        {p.addError && (
          <p role="alert" className="error">
            {p.addError}
          </p>
        )}
      </div>
      {p.exclusions.length > 0 && (
        <details className="exclusions" open>
          <summary>{S.organize.exclusions(p.exclusions.length)}</summary>
          <ul>
            {p.exclusions.map((e) => (
              <li key={e.id}>
                <code>{e.path}</code>{" "}
                <button onClick={() => p.onRestore(e.id)}>{S.organize.restore}</button>
              </li>
            ))}
          </ul>
        </details>
      )}
    </aside>
  );
}
