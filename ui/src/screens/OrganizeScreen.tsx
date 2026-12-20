import { useCallback, useEffect, useRef, useState } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { baseName } from "../format";
import { S } from "../strings";
import type { SuggestionDto, SuggestionFilterDto, SuggestionLevel, TopicDto } from "../types";
import { ExportButton } from "./ExportButton";
import { ClusterPanel } from "./ClusterPanel";
import { MovePanel } from "./MovePanel";
import { useReloadWhenStale } from "../useStale";

const PAGE = 100;
/** The "Đã gán N file" note goes away by itself after this long. */
const NOTE_MS = 8000;
const LEVELS: ("all" | SuggestionLevel)[] = ["all", "high", "medium", "low", "assigned"];

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** False while another screen is shown: stale data is reloaded when it is opened again. */
  active: boolean;
  /** Bumped when a scan, apply, undo or saved settings changed the data under this screen. */
  version: number;
}

export function OrganizeScreen({ api, onError, active, version }: Props) {
  const [topics, setTopics] = useState<TopicDto[] | null>(null);
  const [level, setLevel] = useState<"all" | SuggestionLevel>("all");
  const [topicId, setTopicId] = useState<number | null>(null);
  const [onlyScans, setOnlyScans] = useState(false);
  const [onlyNew, setOnlyNew] = useState(false);
  const [newCount, setNewCount] = useState(0);
  const [items, setItems] = useState<SuggestionDto[]>([]);
  const [total, setTotal] = useState(0);
  const [counts, setCounts] = useState({ high: 0, medium: 0, low: 0, assigned: 0 });
  const [topicCounts, setTopicCounts] = useState<Record<string, number>>({});
  const [loaded, setLoaded] = useState(false);
  // selected file id -> topic it currently has (assigned or suggested), needed to plan moves
  const [selected, setSelected] = useState<Map<number, number | null>>(new Map());
  const [target, setTarget] = useState<number | "">("");
  const [remember, setRemember] = useState<"" | "author" | "folder">("");
  const [note, setNote] = useState<string | null>(null);
  const [thumbs, setThumbs] = useState<Record<number, string | null>>({});
  const [newName, setNewName] = useState("");
  const [topicError, setTopicError] = useState<string | null>(null);
  const [showClusters, setShowClusters] = useState(false);

  const filter = useCallback(
    (offset: number, limit: number): SuggestionFilterDto => ({
      level: level === "all" ? null : level,
      topicId,
      onlyScans,
      onlyNew,
      offset,
      limit,
    }),
    [level, topicId, onlyScans, onlyNew],
  );

  const loadTopics = useCallback(async () => {
    try {
      setTopics(await api.topics());
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    if (!note) return;
    const t = setTimeout(() => setNote(null), NOTE_MS);
    return () => clearTimeout(t);
  }, [note]);

  const seq = useRef(0); // only the newest list request may update the screen
  const reload = useCallback(async () => {
    const mine = ++seq.current;
    try {
      const p = await api.suggestions(filter(0, PAGE));
      if (mine !== seq.current) return;
      setItems(p.items);
      setTotal(p.total);
      setCounts(p.counts);
      setTopicCounts(p.topicCounts);
      setNewCount(p.newCount);
      setLoaded(true);
    } catch (e) {
      if (mine === seq.current) onError(e);
    }
  }, [api, filter, onError]);

  useEffect(() => {
    void loadTopics();
  }, [loadTopics]);
  useEffect(() => {
    void reload();
  }, [reload]);
  const [clusterTick, setClusterTick] = useState(0);
  useReloadWhenStale(version, active, false, async () => {
    setClusterTick((n) => n + 1);
    await Promise.all([reload(), loadTopics()]);
  });

  const more = async () => {
    const mine = seq.current;
    try {
      const p = await api.suggestions(filter(items.length, PAGE));
      if (mine !== seq.current) return; // the filter changed meanwhile
      setItems((cur) => [...cur, ...p.items]);
    } catch (e) {
      onError(e);
    }
  };

  /** Walks every page of a filter (500 at a time). */
  const fetchAll = async (f: (o: number, l: number) => SuggestionFilterDto): Promise<SuggestionDto[]> => {
    const all: SuggestionDto[] = [];
    for (;;) {
      const p = await api.suggestions(f(all.length, 500));
      all.push(...p.items);
      if (p.items.length === 0 || all.length >= p.total) return all;
    }
  };

  /** Changing what is listed ends the "Đã gán" note: it described the previous view. */
  const changeFilter = (apply: () => void) => {
    setNote(null);
    apply();
  };

  const topicName = (id: number | null) => topics?.find((t) => t.id === id)?.name ?? S.organize.unknownTopic;

  const guard = async (fn: () => Promise<void>) => {
    try {
      await fn();
    } catch (e) {
      onError(e);
    }
  };

  const toggleRow = (s: SuggestionDto) =>
    setSelected((cur) => {
      const n = new Map(cur);
      if (n.has(s.fileId)) n.delete(s.fileId);
      else n.set(s.fileId, s.topicId);
      return n;
    });

  const selectAll = () =>
    guard(async () => {
      const all = await fetchAll(filter);
      setSelected(new Map(all.map((s) => [s.fileId, s.topicId])));
    });

  const done = async (n: number, rules: number, note = S.organize.assignedNote(n, rules)) => {
    setNote(note);
    setSelected(new Map());
    await Promise.all([reload(), loadTopics()]);
  };

  const assignSelected = (clear: boolean) =>
    guard(async () => {
      if (!clear && target === "") return;
      const r = await api.assign({
        fileIds: [...selected.keys()],
        topicId: clear ? null : (target as number),
        remember: clear || remember === "" ? null : remember,
      });
      await done(r.assigned, r.rulesAdded);
    });

  const assignFolder = () =>
    guard(async () => {
      const first = [...selected.keys()][0];
      if (first === undefined || target === "") return;
      const r = await api.assignFolder(first, target as number);
      await done(r.assigned, 0);
    });

  const acceptHigh = () =>
    guard(async () => {
      // the same filter as the list (topic, scans, new books), only the level is forced
      const all = await fetchAll((o, l) => ({ ...filter(o, l), level: "high" }));
      const byTopic = new Map<number, number[]>();
      for (const s of all) if (s.topicId !== null) byTopic.set(s.topicId, [...(byTopic.get(s.topicId) ?? []), s.fileId]);
      let n = 0;
      try {
        for (const [t, ids] of byTopic) n += (await api.assign({ fileIds: ids, topicId: t })).assigned;
      } catch (e) {
        // some topics are already assigned: show the real state and say how far it got
        onError(e);
        await done(n, 0, S.organize.acceptPartial(n));
        return;
      }
      await done(n, 0);
    });

  const showCover = (id: number) =>
    guard(async () => {
      try {
        const url = await api.thumbnail(id);
        setThumbs((t) => ({ ...t, [id]: url }));
      } catch {
        setThumbs((t) => ({ ...t, [id]: null }));
      }
    });

  /** A refusal of the backend (duplicate name, bad name) is shown next to the box, not in the page banner. */
  const topicGuard = async (fn: () => Promise<void>) => {
    setTopicError(null);
    try {
      await fn();
    } catch (e) {
      if (isErrorDto(e)) setTopicError(e.message);
      else onError(e);
    }
  };

  const addTopic = () =>
    topicGuard(async () => {
      if (!newName.trim()) return;
      await api.addTopic(newName, null);
      setNewName("");
      await loadTopics();
    });

  const renameTopic = (t: TopicDto) =>
    topicGuard(async () => {
      const name = window.prompt(S.organize.renamePrompt, t.name);
      if (name === null) return;
      await api.renameTopic(t.id, name);
      await loadTopics();
    });

  const removeTopic = (t: TopicDto) =>
    guard(async () => {
      if (!window.confirm(S.organize.removeConfirm(t.name))) return;
      await api.deleteTopic(t.id);
      if (topicId === t.id) setTopicId(null);
      await Promise.all([loadTopics(), reload()]);
    });

  const template = () =>
    guard(async () => {
      setTopics(await api.applyTemplate());
    });

  const markSeen = () =>
    guard(async () => {
      await api.markNewReviewed();
      setOnlyNew(false);
      setNote(S.newBooks.seen);
      await reload();
    });

  const moveItems = [...selected.entries()].flatMap(([fileId, t]) => (t === null ? [] : [{ fileId, topicId: t }]));
  const tabCount = (l: string) => (l === "all" ? counts.high + counts.medium + counts.low + counts.assigned : counts[l as keyof typeof counts]);

  return (
    <section aria-labelledby="organize-title" className="organize">
      <h2 id="organize-title">{S.organize.title}</h2>
      <p className="note">{S.organize.intro}</p>
      <button aria-expanded={showClusters} onClick={() => setShowClusters((v) => !v)}>
        {showClusters ? S.clusters.close : S.clusters.open}
      </button>
      {showClusters && (
        <ClusterPanel
          api={api}
          onError={onError}
          version={clusterTick}
          onChanged={() => {
            void loadTopics();
            void reload();
          }}
        />
      )}
      <div className="organize-layout">
        <aside aria-label={S.organize.topics}>
          <h3>{S.organize.topics}</h3>
          {topics !== null && topics.length === 0 && (
            <>
              <p className="note">{S.organize.noTopics}</p>
              <button className="primary" onClick={template}>
                {S.organize.template}
              </button>
            </>
          )}
          <ul className="topics">
            <li>
              <button aria-pressed={topicId === null} onClick={() => changeFilter(() => setTopicId(null))}>
                {S.organize.allTopics}
              </button>
            </li>
            {(topics ?? []).map((t) => (
              <li key={t.id}>
                <button aria-pressed={topicId === t.id} onClick={() => changeFilter(() => setTopicId(t.id))}>
                  {t.name} ({topicCounts[String(t.id)] ?? 0})
                </button>
                <button aria-label={`${S.organize.rename} ${t.name}`} onClick={() => renameTopic(t)}>
                  {S.organize.rename}
                </button>
                <button aria-label={`${S.organize.remove} ${t.name}`} onClick={() => removeTopic(t)}>
                  {S.organize.remove}
                </button>
              </li>
            ))}
          </ul>
          <div className="field">
          <div className="row">
            <input
              aria-label={S.organize.topicName}
              placeholder={S.organize.topicName}
              value={newName}
              onChange={(e) => {
                setNewName(e.target.value);
                setTopicError(null);
              }}
              onKeyDown={(e) => e.key === "Enter" && void addTopic()}
            />
            <button onClick={addTopic}>{S.organize.addTopic}</button>
          </div>
          {topicError && (
            <p role="alert" className="error">
              {topicError}
            </p>
          )}
          </div>
        </aside>
        <div className="organize-main">
          <div className="filters" role="group" aria-label={S.organize.levelFilter}>
            {LEVELS.map((l) => (
              <button key={l} aria-pressed={level === l} onClick={() => changeFilter(() => setLevel(l))}>
                {S.organize.levels[l]} ({tabCount(l)})
              </button>
            ))}
            <label>
              <input type="checkbox" checked={onlyScans} onChange={(e) => changeFilter(() => setOnlyScans(e.target.checked))} /> {S.organize.onlyScans}
            </label>
            <label>
              <input type="checkbox" checked={onlyNew} onChange={(e) => changeFilter(() => setOnlyNew(e.target.checked))} /> {S.newBooks.filter} ({newCount})
            </label>
            <button onClick={markSeen} disabled={newCount === 0}>
              {S.newBooks.markSeen}
            </button>
            <ExportButton api={api} kind="books" filter={filter(0, 500)} onError={onError} />
            <button onClick={acceptHigh} disabled={counts.high === 0}>
              {S.organize.acceptHigh}
            </button>
          </div>
          {note && <p className="positive">{note}</p>}
          {!loaded ? (
            <p className="note">{S.organize.loading}</p>
          ) : items.length === 0 ? (
            <p className="note">{S.organize.empty}</p>
          ) : (
            <>
              <ul className="suggestions">
                {items.map((s) => (
                  <li key={s.fileId} className="card">
                    <label>
                      <input type="checkbox" aria-label={`${S.organize.select} ${baseName(s.path)}`} checked={selected.has(s.fileId)} onChange={() => toggleRow(s)} />
                      <strong>{s.title ?? baseName(s.path)}</strong>
                    </label>
                    <span className="note">{[s.author, s.year].filter(Boolean).join(" · ")}</span>
                    {s.isNew && <span className="badge">{S.newBooks.badge}</span>}
                    {s.isScan && <span className="badge ext">{S.organize.scan}</span>}
                    <span className="badge">
                      {topicName(s.topicId)} · {S.organize.confidence(Math.round(s.confidence * 100))}
                    </span>
                    <ul className="reasons">
                      {s.reasons.map((r, i) => (
                        <li key={i}>{r.text}</li>
                      ))}
                    </ul>
                    <code>{s.path}</code>
                    {s.isScan &&
                      (thumbs[s.fileId] ? (
                        <img alt={S.organize.coverAlt(baseName(s.path))} src={thumbs[s.fileId] ?? ""} />
                      ) : thumbs[s.fileId] === null ? (
                        <span className="note">{S.organize.coverFail}</span>
                      ) : (
                        <button onClick={() => showCover(s.fileId)}>{S.organize.cover}</button>
                      ))}
                  </li>
                ))}
              </ul>
              <p className="note">{S.organize.shown(items.length, total)}</p>
              {items.length < total && <button onClick={more}>{S.organize.more}</button>}
            </>
          )}
          <div className="bar">
            <span>{S.organize.selectedCount(selected.size)}</span>
            <button onClick={selectAll} disabled={total === 0}>
              {S.organize.selectAll(total)}
            </button>
            <button onClick={() => setSelected(new Map())} disabled={selected.size === 0}>
              {S.organize.clearSelection}
            </button>
            <select aria-label={S.organize.assignTo} value={target} onChange={(e) => setTarget(e.target.value === "" ? "" : Number(e.target.value))}>
              <option value="">{S.organize.choose}</option>
              {(topics ?? []).map((t) => (
                <option key={t.id} value={t.id}>
                  {t.name}
                </option>
              ))}
            </select>
            <select aria-label={S.organize.remember} value={remember} onChange={(e) => setRemember(e.target.value as "" | "author" | "folder")}>
              <option value="">{S.organize.rememberNone}</option>
              <option value="author">{S.organize.rememberAuthor}</option>
              <option value="folder">{S.organize.rememberFolder}</option>
            </select>
            <button className="primary" disabled={selected.size === 0 || target === ""} onClick={() => assignSelected(false)}>
              {S.organize.assign}
            </button>
            <button disabled={selected.size === 0 || target === ""} onClick={assignFolder}>
              {S.organize.assignFolder}
            </button>
            <button disabled={selected.size === 0} onClick={() => assignSelected(true)}>
              {S.organize.clear}
            </button>
          </div>
          <MovePanel api={api} items={moveItems} selectedCount={selected.size} onError={onError} onMoved={() => { setSelected(new Map()); void Promise.all([reload(), loadTopics()]); }} />
        </div>
      </div>
    </section>
  );
}
