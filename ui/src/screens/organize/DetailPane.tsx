import { baseName } from "../../format";
import { S } from "../../strings";
import type { SuggestionDto } from "../../types";

interface Props {
  book: SuggestionDto;
  cover: string | null | undefined;
  topicName: (id: number | null) => string;
  onCover: (id: number) => void;
  onOpen: (path: string) => void;
  onReveal: (path: string) => void;
  onExcludeFile: (s: SuggestionDto) => void;
  onExcludeFolder: (s: SuggestionDto) => void;
  onRemoveTag: (s: SuggestionDto, topicId: number) => void;
}

/** Everything about the current book: why it was suggested and what can be done with it. */
export function DetailPane({ book: s, cover, topicName, onCover, onOpen, onReveal, onExcludeFile, onExcludeFolder, onRemoveTag }: Props) {
  return (
    <section className="detail panel" aria-label={S.organize.detail}>
      <h3>{s.title ?? baseName(s.path)}</h3>
      <p className="note">{[s.author, s.year].filter(Boolean).join(" · ")}</p>
      <code className="detail-path">{s.path}</code>
      {s.tagIds.length > 0 && (
        <div className="suggestion-badges">
          {s.tagIds.map((tid) => (
            <span key={tid} className="badge">
              {topicName(tid)}{" "}
              <button aria-label={S.organize.tagRemove(topicName(tid))} onClick={() => onRemoveTag(s, tid)}>
                ×
              </button>
            </span>
          ))}
        </div>
      )}
      {s.reasons.length > 0 && (
        <>
          <h4>{S.organize.why}</h4>
          <ul className="reasons">
            {s.reasons.map((r, i) => (
              <li key={i}>{r.text}</li>
            ))}
          </ul>
        </>
      )}
      <div className="row suggestion-actions">
        <button className="open-file" aria-label={`${S.organize.openFile}: ${s.path}`} onClick={() => onOpen(s.path)}>
          {S.organize.openFile}
        </button>
        <button className="open-folder" aria-label={`${S.organize.openFolder}: ${s.path}`} onClick={() => onReveal(s.path)}>
          {S.organize.openFolder}
        </button>
        <button onClick={() => onExcludeFile(s)}>{S.organize.excludeFile}</button>
        <button onClick={() => onExcludeFolder(s)}>{S.organize.excludeFolder}</button>
      </div>
      {s.isScan &&
        (cover ? (
          <img alt={S.organize.coverAlt(baseName(s.path))} src={cover} />
        ) : cover === null ? (
          <span className="note">{S.organize.coverFail}</span>
        ) : (
          <button className="cover-btn" onClick={() => onCover(s.fileId)}>
            {S.organize.cover}
          </button>
        ))}
    </section>
  );
}
