import { useRef, type KeyboardEvent } from "react";
import { baseName } from "../../format";
import { S } from "../../strings";
import type { SuggestionDto } from "../../types";

interface Props {
  items: SuggestionDto[];
  selected: Map<number, number | null>;
  currentId: number | null;
  topicName: (id: number | null) => string;
  onToggle: (s: SuggestionDto) => void;
  onCurrent: (id: number) => void;
  onConfirm: (s: SuggestionDto) => void;
}

/** A suggestion the user can accept as it stands. */
export const confirmable = (s: SuggestionDto) => !s.assigned && s.topicId !== null;

export function sourceText(s: SuggestionDto): string {
  if (!s.assigned) return S.organize.confidence(Math.round(s.confidence * 100));
  return s.source === "auto" ? S.organize.sourceAuto : S.organize.sourceManual;
}

export function BookList({ items, selected, currentId, topicName, onToggle, onCurrent, onConfirm }: Props) {
  const body = useRef<HTMLTableSectionElement>(null);
  // Up and Down walk the titles, so the list can be reviewed without the mouse
  const walk = (e: KeyboardEvent) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    const titles = [...(body.current?.querySelectorAll<HTMLButtonElement>("button.book-title") ?? [])];
    const at = items.findIndex((s) => s.fileId === currentId);
    const next = Math.min(titles.length - 1, Math.max(0, at + (e.key === "ArrowDown" ? 1 : -1)));
    const item = items[next];
    if (!item) return;
    e.preventDefault();
    onCurrent(item.fileId);
    titles[next]?.focus();
  };
  return (
    <div className="book-list">
      <table>
        <thead>
          <tr>
            <th>
              <span className="sr-only">{S.organize.select}</span>
            </th>
            <th>{S.organize.bookCol}</th>
            <th>
              <span className="sr-only">{S.organize.confirmSuggestion}</span>
            </th>
          </tr>
        </thead>
        <tbody ref={body} onKeyDown={walk}>
          {items.map((s) => (
            <tr key={s.fileId} data-current={s.fileId === currentId || undefined} onClick={() => onCurrent(s.fileId)}>
              <td>
                <input type="checkbox" aria-label={`${S.organize.select} ${baseName(s.path)}`} checked={selected.has(s.fileId)} onChange={() => onToggle(s)} />
              </td>
              <td className="book-cell">
                <button className="book-title" title={s.path} onClick={() => onCurrent(s.fileId)} onFocus={() => onCurrent(s.fileId)}>
                  {s.title ?? baseName(s.path)}
                </button>
                <div className="book-meta">
                <span className="badge">
                  {topicName(s.topicId)} · {sourceText(s)}
                </span>
                {s.isNew && <span className="badge">{S.newBooks.badge}</span>}
                {s.isScan && <span className="badge ext">{S.organize.scan}</span>}
                  <span className="note">{[s.author, s.year].filter(Boolean).join(" · ")}</span>
                </div>
              </td>
              <td>
                {confirmable(s) && (
                  <button
                    aria-label={`${S.organize.confirmSuggestion}: ${baseName(s.path)}`}
                    onClick={(e) => {
                      e.stopPropagation();
                      onConfirm(s);
                    }}
                  >
                    {S.organize.confirmSuggestion}
                  </button>
                )}
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
