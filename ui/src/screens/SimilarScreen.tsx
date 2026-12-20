import { useCallback, useEffect, useMemo, useState } from "react";
import type { Api } from "../api";
import { baseName, formatBytes, formatDate } from "../format";
import { useReloadWhenStale } from "../useStale";
import { S } from "../strings";
import type { SimilarGroupDto, SimilarReportDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  /** False while another screen is shown: no request is made for a hidden screen. */
  active: boolean;
  version: number;
}

// Review only: there is deliberately no delete or move action on this screen.
export function SimilarScreen({ api, onError, active, version }: Props) {
  const [report, setReport] = useState<SimilarReportDto | null>(null);
  const [filter, setFilter] = useState<string>("all");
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

  const shown = useMemo(
    () => {
      const kindsLeft = new Set<string>((report?.groups ?? []).map((g) => g.kind));
      const f = filter === "all" || kindsLeft.has(filter) ? filter : "all";
      return (report?.groups ?? []).filter((g) => f === "all" || g.kind === f);
    },
    [report, filter],
  );

  const dismiss = async (g: SimilarGroupDto) => {
    try {
      await api.dismissSimilar(g.id);
      setReport((r) => (r ? { ...r, groups: r.groups.filter((x) => x.id !== g.id) } : r));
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
  const kinds = Object.keys(S.similar.kind).filter((k) => report.groups.some((g) => g.kind === k));
  const activeFilter = filter === "all" || kinds.includes(filter) ? filter : "all";
  return (
    <section aria-labelledby="similar-title">
      <h2 id="similar-title">{S.similar.title}</h2>
      <p className="note">{S.similar.intro}</p>
      {report.skippedBlocks > 0 && <p className="warn">{S.similar.skipped(report.skippedBlocks, report.skippedFiles)}</p>}
      {report.groups.length === 0 ? (
        <p className="positive">{S.similar.empty}</p>
      ) : (
        <>
          <div className="filters" role="group" aria-label={S.similar.filterBy}>
            {["all", ...kinds].map((k) => (
              <button key={k} aria-pressed={activeFilter === k} onClick={() => setFilter(k)}>
                {k === "all" ? S.similar.filterAll : S.similar.kind[k]}
              </button>
            ))}
          </div>
          <ul className="groups">
            {shown.map((g) => (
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
                <button onClick={() => dismiss(g)}>{S.similar.dismiss}</button>
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}
