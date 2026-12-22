import { useCallback, useEffect, useState, type ComponentProps } from "react";
import type { Api } from "../api";
import { isErrorDto } from "../api";
import { S } from "../strings";
import type { ClassificationExclusionDto, SuggestionApplyDto, SuggestionDto, SuggestionFilterDto, TopicDto } from "../types";
import { ConfirmDialog } from "../ConfirmDialog";
import { ExportButton } from "./ExportButton";
import { ClusterPanel } from "./ClusterPanel";
import { MovePanel } from "./MovePanel";
import { useReloadWhenStale } from "../useStale";
import { useMedia } from "../useMedia";
import { Pager } from "../ui/Pager";
import { ActionBar } from "./organize/ActionBar";
import { BookList, confirmable } from "./organize/BookList";
import { DetailPane } from "./organize/DetailPane";
import { TopicTree } from "./organize/TopicTree";
import { PAGE, useSuggestions, type Level } from "./organize/useSuggestions";

/** The "Đã gán N file" note goes away by itself after this long. */
const NOTE_MS = 8000;
const LEVELS: Level[] = ["all", "high", "medium", "low", "assigned"];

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
  const list = useSuggestions(api, onError);
  const { level, topicId, onlyScans, onlyNew, items, total, counts, topicCounts, newCount, loaded, loading, filter, reload } = list;
  // selected file id -> topic it currently has (assigned or suggested), needed to plan moves
  const [selected, setSelected] = useState<Map<number, number | null>>(new Map());
  const [note, setNote] = useState<string | null>(null);
  const [thumbs, setThumbs] = useState<Record<number, string | null>>({});
  const [topicError, setTopicError] = useState<string | null>(null);
  const [showClusters, setShowClusters] = useState(false);
  const [exclusions, setExclusions] = useState<ClassificationExclusionDto[]>([]);
  /** The book shown in the detail pane. */
  const [currentId, setCurrentId] = useState<number | null>(null);
  /** The user's choice about the topic tree; unset, it is open where there is room. */
  const [treeChoice, setTreeChoice] = useState<boolean | null>(null);
  const narrow = useMedia("(max-width: 900px)");
  const treeOpen = treeChoice ?? !narrow;
  /** The last bulk acceptance, while it can still be taken back from here. */
  const [accepted, setAccepted] = useState<SuggestionApplyDto | null>(null);
  /** The pending question; it keeps the object it was opened for. */
  const [ask, setAsk] = useState<Omit<ComponentProps<typeof ConfirmDialog>, "onClose"> | null>(null);

  const loadTopics = useCallback(async () => {
    try {
      setTopics(await api.topics());
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  const loadExclusions = useCallback(async () => {
    try {
      setExclusions(await api.classificationExclusions());
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    if (!note) return;
    const t = setTimeout(() => setNote(null), NOTE_MS);
    return () => clearTimeout(t);
  }, [note]);

  useEffect(() => {
    void loadTopics();
    void loadExclusions();
  }, [loadTopics, loadExclusions]);
  const [clusterTick, setClusterTick] = useState(0);
  useReloadWhenStale(version, active, false, async () => {
    setClusterTick((n) => n + 1);
    await Promise.all([reload(), loadTopics(), loadExclusions()]);
  });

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

  const assign = (topicId: number | null, remember: "author" | "folder" | null) =>
    guard(async () => {
      const r = await api.assign({ fileIds: [...selected.keys()], topicId, remember });
      await done(r.assigned, r.rulesAdded, topicId === null ? S.organize.unassignedNote(r.assigned) : undefined);
    });

  const assignFolder = (topicId: number) =>
    guard(async () => {
      const first = [...selected.keys()][0];
      if (first === undefined) return;
      const r = await api.assignFolder(first, topicId);
      await done(r.assigned, 0);
    });

  /** "Đúng": take one book's suggestion as the user's own choice and go on to the next. */
  const confirmOne = (s: SuggestionDto) =>
    guard(async () => {
      const at = items.findIndex((x) => x.fileId === s.fileId);
      const next = items[at + 1] ?? items[at - 1];
      await api.assign({ fileIds: [s.fileId], topicId: s.topicId, remember: null });
      setNote(S.organize.assignedNote(1, 0));
      if (next) setCurrentId(next.fileId);
      setSelected((cur) => {
        const n = new Map(cur);
        n.delete(s.fileId);
        return n;
      });
      await Promise.all([reload(), loadTopics()]);
    });

  // high and medium suggestions can be taken in bulk; on a level tab only that level
  const acceptable = level === "all" ? counts.high + counts.medium : level === "high" || level === "medium" ? counts[level] : 0;

  const acceptSuggested = () => {
    const wanted = filter(0, PAGE); // the list as it is now, whatever changes before the answer
    setAsk({
      title: S.organize.acceptTitle,
      message: S.organize.acceptMessage(acceptable),
      confirmLabel: S.organize.acceptAction,
      onConfirm: () =>
        void guard(async () => {
          const r = await api.applySuggestions(wanted);
          setAccepted(r.assigned > 0 ? r : null);
          await done(0, 0, S.organize.acceptDone(r.assigned, r.tagged));
        }),
    });
  };

  const undoAccepted = (batchId: number) =>
    guard(async () => {
      setAccepted(null);
      const removed = await api.undoSuggestions(batchId);
      await done(0, 0, S.organize.acceptUndone(removed));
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

  const addTopic = async (name: string) => {
    let added = false;
    await topicGuard(async () => {
      await api.addTopic(name, null);
      added = true;
      await loadTopics();
    });
    return added;
  };

  const renameTopic = (t: TopicDto) =>
    setAsk({
      title: S.organize.renameTitle,
      input: { label: S.organize.renamePrompt, initial: t.name },
      confirmLabel: S.organize.rename,
      onConfirm: (name) =>
        void topicGuard(async () => {
          await api.renameTopic(t.id, name);
          await loadTopics();
        }),
    });

  const removeTopic = (t: TopicDto) =>
    guard(async () => {
      // books assigned to or tagged with this topic; suggestions alone lose nothing
      const linked = await api.suggestions({ level: "assigned", topicId: t.id, onlyScans: false, onlyNew: false, offset: 0, limit: 1 });
      setAsk({
        title: S.organize.removeTitle(t.name),
        message: S.organize.removeMessage(linked.total),
        confirmLabel: S.organize.removeAction,
        onConfirm: () =>
          void guard(async () => {
            await api.deleteTopic(t.id);
            if (topicId === t.id) list.setTopicId(null);
            await Promise.all([loadTopics(), reload()]);
          }),
      });
    });

  const template = () =>
    guard(async () => {
      const r = await api.applyTemplate();
      setTopics(r.topics);
      setNote(S.organize.templateDone(r.createdTopics));
      setSelected(new Map());
      setClusterTick((n) => n + 1);
      await Promise.all([reload(), loadExclusions()]);
    });

  const tagSelected = (tagTopic: number) =>
    guard(async () => {
      const r = await api.tagFiles({ fileIds: [...selected.keys()], topicId: tagTopic, add: true });
      setNote(S.organize.tagNote(r.updated));
      await Promise.all([reload(), loadTopics()]);
    });

  const removeTag = (s: SuggestionDto, topicId: number) =>
    guard(async () => {
      const r = await api.tagFiles({ fileIds: [s.fileId], topicId, add: false });
      setNote(S.organize.tagNote(r.updated));
      await Promise.all([reload(), loadTopics()]);
    });

  const folderOf = (path: string) => path.replace(/[\\/][^\\/]*$/, "");

  const openFile = (path: string) =>
    guard(async () => {
      await api.openFile(path);
    });

  const reveal = (path: string) =>
    guard(async () => {
      await api.reveal(path);
    });

  const excludeFile = (s: SuggestionDto) =>
    guard(async () => {
      const r = await api.excludeFile(s.fileId);
      setNote(S.organize.excludeDone(r.hiddenFiles));
      setSelected((cur) => {
        const n = new Map(cur);
        n.delete(s.fileId);
        return n;
      });
      setClusterTick((n) => n + 1);
      await Promise.all([reload(), loadExclusions(), loadTopics()]);
    });

  const excludeFolder = (s: SuggestionDto) => {
    const folder = folderOf(s.path);
    setAsk({
      title: S.organize.excludeFolderTitle,
      message: S.organize.excludeFolderConfirm(folder),
      confirmLabel: S.organize.excludeFolder,
      onConfirm: () =>
        void guard(async () => {
          const r = await api.excludeFolder(s.fileId);
          setNote(S.organize.excludeDone(r.hiddenFiles));
          setSelected((cur) => {
            const n = new Map(cur);
            n.delete(s.fileId);
            return n;
          });
          setClusterTick((n) => n + 1);
          await Promise.all([reload(), loadExclusions(), loadTopics()]);
        }),
    });
  };

  const restoreExclusion = (id: number) =>
    guard(async () => {
      await api.restoreClassificationExclusion(id);
      setNote(S.organize.restored);
      setClusterTick((n) => n + 1);
      await Promise.all([reload(), loadExclusions(), loadTopics()]);
    });

  const markSeen = () =>
    guard(async () => {
      await api.markNewReviewed();
      list.setOnlyNew(false);
      setNote(S.newBooks.seen);
      await reload();
    });

  const moveItems = [...selected.entries()].flatMap(([fileId, t]) => (t === null ? [] : [{ fileId, topicId: t }]));
  const tabCount = (l: string) => (l === "all" ? counts.high + counts.medium + counts.low + counts.assigned : counts[l as keyof typeof counts]);
  const current = items.find((s) => s.fileId === currentId) ?? items[0];

  return (
    <section aria-labelledby="organize-title" className="organize">
      <h2 id="organize-title">{S.organize.title}</h2>
      <p className="note">{S.organize.intro}</p>
      <div className="filters" role="group" aria-label={S.organize.levelFilter}>
        <button aria-expanded={treeOpen} onClick={() => setTreeChoice(!treeOpen)}>
          {S.organize.topics}
        </button>
        {LEVELS.map((l) => (
          <button key={l} aria-pressed={level === l} onClick={() => changeFilter(() => list.setLevel(l))}>
            {S.organize.levels[l]} ({tabCount(l)})
          </button>
        ))}
        <label>
          <input type="checkbox" checked={onlyScans} onChange={(e) => changeFilter(() => list.setOnlyScans(e.target.checked))} /> {S.organize.onlyScans}
        </label>
        <label>
          <input type="checkbox" checked={onlyNew} onChange={(e) => changeFilter(() => list.setOnlyNew(e.target.checked))} /> {S.newBooks.filter} ({newCount})
        </label>
        <button onClick={markSeen} disabled={newCount === 0}>
          {S.newBooks.markSeen}
        </button>
        <button aria-expanded={showClusters} onClick={() => setShowClusters((v) => !v)}>
          {showClusters ? S.clusters.close : S.clusters.open}
        </button>
        <ExportButton api={api} kind="books" filter={filter(0, 500)} onError={onError} />
        <button onClick={acceptSuggested} disabled={acceptable === 0}>
          {S.organize.acceptSuggested(acceptable)}
        </button>
        {accepted && <button onClick={() => undoAccepted(accepted.batchId)}>{S.organize.acceptUndo}</button>}
      </div>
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
      {note && <p className="positive">{note}</p>}
      <div className={treeOpen ? "organize-layout" : "organize-layout no-tree"}>
        {treeOpen && (
          <TopicTree
            topics={topics}
            counts={topicCounts}
            selected={topicId}
            onSelect={(id) => changeFilter(() => list.setTopicId(id))}
            onRename={renameTopic}
            onRemove={removeTopic}
            onTemplate={template}
            onAdd={addTopic}
            addError={topicError}
            onTyping={() => setTopicError(null)}
            exclusions={exclusions}
            onRestore={restoreExclusion}
          />
        )}
        <div className="organize-main">
          {loading && (
            <p className="note" role="status">
              {S.organize.loading}
            </p>
          )}
          {!loaded ? (
            !loading && <p className="note">{S.organize.loading}</p>
          ) : items.length === 0 ? (
            !loading && <p className="note">{S.organize.empty}</p>
          ) : (
            <>
              <div className="books">
                <BookList
                  items={items}
                  selected={selected}
                  currentId={current?.fileId ?? null}
                  topicName={topicName}
                  onToggle={toggleRow}
                  onCurrent={setCurrentId}
                  onConfirm={confirmOne}
                />
                {current && (
                  <div className="detail-column">
                    {confirmable(current) && (
                      <button className="primary" onClick={() => void confirmOne(current)}>
                        {S.organize.confirmDetail}
                      </button>
                    )}
                    <DetailPane
                      book={current}
                      cover={thumbs[current.fileId]}
                      topicName={topicName}
                      onCover={showCover}
                      onOpen={(path) => void openFile(path)}
                      onReveal={(path) => void reveal(path)}
                      onExcludeFile={excludeFile}
                      onExcludeFolder={excludeFolder}
                      onRemoveTag={removeTag}
                    />
                  </div>
                )}
              </div>
              <Pager page={list.page} pages={Math.ceil(total / PAGE)} total={total} onPage={list.setPage} />
            </>
          )}
          <ActionBar
            topics={topics ?? []}
            selectedCount={selected.size}
            total={total}
            onSelectAll={selectAll}
            onClearSelection={() => setSelected(new Map())}
            onAssign={assign}
            onAssignFolder={assignFolder}
            onUnassign={() => void assign(null, null)}
            onTag={tagSelected}
          />
          <MovePanel api={api} items={moveItems} selectedCount={selected.size} onError={onError} onMoved={() => { setSelected(new Map()); void Promise.all([reload(), loadTopics()]); }} />
        </div>
      </div>
      {ask && <ConfirmDialog {...ask} onClose={() => setAsk(null)} />}
    </section>
  );
}
