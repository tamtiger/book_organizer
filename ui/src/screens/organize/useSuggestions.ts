import { useCallback, useEffect, useRef, useState } from "react";
import type { Api } from "../../api";
import type { SuggestionDto, SuggestionFilterDto, SuggestionLevel } from "../../types";

export const PAGE = 100;
export type Level = "all" | SuggestionLevel;

/** The filtered, server-paged book list behind the classification screen. */
export function useSuggestions(api: Api, onError: (e: unknown) => void) {
  const [level, setLevel] = useState<Level>("all");
  const [topicId, setTopicId] = useState<number | null>(null);
  const [onlyScans, setOnlyScans] = useState(false);
  const [onlyNew, setOnlyNew] = useState(false);
  const [page, setPage] = useState(0);
  const [items, setItems] = useState<SuggestionDto[]>([]);
  const [total, setTotal] = useState(0);
  const [counts, setCounts] = useState({ high: 0, medium: 0, low: 0, assigned: 0 });
  const [topicCounts, setTopicCounts] = useState<Record<string, number>>({});
  const [newCount, setNewCount] = useState(0);
  const [loaded, setLoaded] = useState(false);
  const [loading, setLoading] = useState(false);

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

  const seq = useRef(0); // only the newest list request may update the screen
  const reload = useCallback(async () => {
    const mine = ++seq.current;
    setLoading(true);
    try {
      const p = await api.suggestions(filter(page * PAGE, PAGE));
      if (mine !== seq.current) return;
      // the list shrank under this page: step back to the last one there is
      if (p.items.length === 0 && page > 0) {
        setPage(Math.max(0, Math.ceil(p.total / PAGE) - 1));
        return;
      }
      setItems(p.items);
      setTotal(p.total);
      setCounts(p.counts);
      setTopicCounts(p.topicCounts);
      setNewCount(p.newCount);
      setLoaded(true);
    } catch (e) {
      if (mine === seq.current) onError(e);
    } finally {
      if (mine === seq.current) setLoading(false);
    }
  }, [api, filter, page, onError]);

  useEffect(() => {
    void reload();
  }, [reload]);

  /** Changing what is listed starts again from the first page. */
  const firstPage = <T,>(set: (v: T) => void) => (v: T) => {
    setPage(0);
    set(v);
  };

  return {
    level,
    setLevel: firstPage(setLevel),
    topicId,
    setTopicId: firstPage(setTopicId),
    onlyScans,
    setOnlyScans: firstPage(setOnlyScans),
    onlyNew,
    setOnlyNew: firstPage(setOnlyNew),
    page,
    setPage,
    items,
    total,
    counts,
    topicCounts,
    newCount,
    loaded,
    loading,
    filter,
    reload,
  };
}
