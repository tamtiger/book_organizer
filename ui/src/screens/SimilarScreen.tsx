import { useCallback, useEffect, useMemo, useState } from "react";
import type { Api } from "../api";
import { baseName, formatBytes, formatDate } from "../format";
import { useReloadWhenStale } from "../useStale";
import { S } from "../strings";
import { Pager } from "../ui/Pager";
import type { SimilarGroupDto, SimilarReportDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** False while another screen is shown: no request is made for a hidden screen. */
  active: boolean;
  version: number;
}

const PAGE = 20;

// Review only: there is deliberately no delete or move action on this screen.
export function SimilarScreen({ api, onError, active, version }: Props) {
  const [report, setReport] = useState<SimilarReportDto | null>(null);
  const [filter, setFilter] = useState<string>("all");
  const [asked, setPage] = useState(0);
  const [failed, setFailed] = useState(false);

  const load = useCallback(async () => {
    setFailed(false);
    try {
      setReport(await api.similarGroups());
    } catch (e) {
      setFailed(true);
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    void load();
  }, [load]);
  useReloadWhenStale(version, active, false, load);

  const kinds = useMemo(() => Object.keys(S.similar.kind).filter((k) => report?.groups.some((g) => g.kind === k)), [report]);
  const hidden = report?.dismissed.length ?? 0;
  // a filter with nothing left behind it falls back to the whole list
  const activeFilter = filter === "all" || (filter === "dismissed" && hidden > 0) || kinds.includes(filter) ? filter : "all";
  const shown = (activeFilter === "dismissed" ? report?.dismissed : report?.groups.filter((g) => activeFilter === "all" || g.kind === activeFilter)) ?? [];
  const pages = Math.max(1, Math.ceil(shown.length / PAGE));
  const page = Math.min(asked, pages - 1);
  const pick = (f: string) => {
    setFilter(f);
    setPage(0);
  };

  const dismiss = async (g: SimilarGroupDto) => {
    try {
      await api.dismissSimilar(g.id);
      setReport((r) => (r ? { ...r, groups: r.groups.filter((x) => x.id !== g.id), dismissed: [...r.dismissed, g] } : r));
    } catch (e) {
      onError(e);
    }
  };

  const restore = async (g: SimilarGroupDto) => {
    try {
      await api.restoreSimilar(g.id);
      await load();
    } catch (e) {
      onError(e);
    }
  };

  const reveal = async (path: string) => {
    try {
      await api.reveal(path);
    } catch (e) {
      onError(e);
    }
  };

  if (report === null) {
    return (
      <section>
        <h2>{S.similar.title}</h2>
        {failed ? (
          <p className="warn">
            {S.similar.loadFailed} <button onClick={load}>{S.similar.retry}</button>
          </p>
        ) : (
          <p className="note">{S.similar.loading}</p>
        )}
      </section>
    );
  }
  return (
    <section aria-labelledby="similar-title">
      <h2 id="similar-title">{S.similar.title}</h2>
      <p className="note">{S.similar.intro}</p>
      {report.skippedBlocks > 0 && <p className="warn">{S.similar.skipped(report.skippedBlocks, report.skippedFiles)}</p>}
      {report.groups.length === 0 && hidden === 0 ? (
        <p className="positive">{S.similar.empty}</p>
      ) : (
        <>
          <div className="filters" role="group" aria-label={S.similar.filterBy}>
            {["all", ...kinds].map((k) => (
              <button key={k} aria-pressed={activeFilter === k} onClick={() => pick(k)}>
                {k === "all" ? S.similar.filterAll : S.similar.kind[k]}
              </button>
            ))}
            {hidden > 0 && (
              <button aria-pressed={activeFilter === "dismissed"} onClick={() => pick("dismissed")}>
                {S.similar.dismissed(hidden)}
              </button>
            )}
          </div>
          <ul className="groups">
            {shown.slice(page * PAGE, (page + 1) * PAGE).map((g) => (
              <li key={g.id} className="group">
                <header>
                  <strong>{S.similar.kind[g.kind] ?? g.kind}</strong>
                  <span>{S.similar.members(g.members.length)}</span>
                </header>
                <p className="note">{g.reason}</p>
                {g.keepAll && <p className="note">{S.similar.keepAll}</p>}
                <ul className="compare">
                  {g.members.map((m, i) => (
                    <li key={m.id} className="card">
                      <strong>{baseName(m.path)}</strong>
                      {i === g.keepIndex && (
                        <span className="badge" title={g.keepReason}>
                          {S.similar.keepSuggest}
                        </span>
                      )}
                      <dl>
                        <dt>{S.similar.col.format}</dt>
                        <dd>{m.ext ? m.ext.toUpperCase() : "—"}</dd>
                        <dt>{S.similar.col.size}</dt>
                        <dd>{formatBytes(m.size)}</dd>
                        <dt>{S.similar.col.date}</dt>
                        <dd>{formatDate(m.mtimeSecs)}</dd>
                        <dt>{S.similar.col.volume}</dt>
                        <dd>{m.volumeId ?? "—"}</dd>
                      </dl>
                      <code>{m.path}</code>
                      <button aria-label={`${S.similar.open}: ${baseName(m.path)}`} onClick={() => reveal(m.path)}>
                        {S.similar.open}
                      </button>
                    </li>
                  ))}
                </ul>
                {activeFilter === "dismissed" ? (
                  <button onClick={() => restore(g)}>{S.similar.restore}</button>
                ) : (
                  <button onClick={() => dismiss(g)}>{S.similar.dismiss}</button>
                )}
              </li>
            ))}
          </ul>
          <Pager page={page} pages={pages} total={shown.length} onPage={setPage} />
        </>
      )}
    </section>
  );
}
