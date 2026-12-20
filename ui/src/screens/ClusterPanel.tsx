import { useCallback, useEffect, useState } from "react";
import type { Api } from "../api";
import { useReloadWhenStale } from "../useStale";
import { S } from "../strings";
import type { ClassificationReportDto, ClusterDto, ClustersDto } from "../types";

interface Props {
  api: Api;
  onError: (e: unknown) => void;
  onChanged: () => void;
  /** Bumped when the data under the panel changed (a hidden or busy panel reloads later). */
  version?: number;
  active?: boolean;
}

const pct = (x: number | null) => (x === null ? "—" : `${Math.round(x * 100)}%`);

export function ClusterPanel({ api, onError, onChanged, version = 0, active = true }: Props) {
  const [data, setData] = useState<ClustersDto | null>(null);
  const [report, setReport] = useState<ClassificationReportDto | null>(null);
  const [names, setNames] = useState<Record<number, string>>({});
  const [note, setNote] = useState<string | null>(null);

  const load = useCallback(async () => {
    try {
      const [c, r] = await Promise.all([api.clusters(), api.classificationReport()]);
      setData(c);
      setReport(r);
      // suggest the top words as the starting name
      setNames(Object.fromEntries(c.clusters.map((x) => [x.id, x.keywords.slice(0, 2).join(" ")])));
    } catch (e) {
      onError(e);
    }
  }, [api, onError]);

  useEffect(() => {
    void load();
  }, [load]);
  useReloadWhenStale(version, active, false, load);

  const create = async (c: ClusterDto) => {
    const name = (names[c.id] ?? "").trim();
    if (!name) {
      onError({ code: "bad_topic_name", message: S.clusters.nameRequired });
      return;
    }
    let t;
    try {
      t = await api.addTopic(name, null);
    } catch (e) {
      onError(e);
      return;
    }
    try {
      const r = await api.assign({ fileIds: c.fileIds, topicId: t.id });
      setNote(S.clusters.done(r.assigned, name));
    } catch (e) {
      onError(e);
    }
    // the topic exists now, even if assigning failed: show it and refresh the groups
    onChanged();
    await load();
  };

  return (
    <section aria-label={S.clusters.title} className="clusters">
      <h3>{S.clusters.title}</h3>
      <p className="note">{S.clusters.intro}</p>
      {report && (
        <p className="note">
          <strong>{S.clusters.reportTitle}:</strong>{" "}
          {report.labelled === 0 ? S.clusters.reportEmpty : S.clusters.report(report.labelled, report.predicted, pct(report.accuracy), pct(report.coverage))}
        </p>
      )}
      {data && <p className="note">{S.clusters.considered(data.considered, data.skipped)}</p>}
      {note && <p className="positive">{note}</p>}
      <button onClick={load}>{S.clusters.refresh}</button>
      {data && data.clusters.length === 0 && <p className="note">{S.clusters.none}</p>}
      <ul className="cluster-list">
        {data?.clusters.map((c) => (
          <li key={c.id} className="card">
            <strong>{c.keywords.join(", ")}</strong> <span className="note">{S.clusters.size(c.size)}</span>
            <ul>
              {c.samples.map((s, i) => (
                <li key={i}>{s}</li>
              ))}
            </ul>
            <div className="row">
              <input
                aria-label={`${S.clusters.name} ${c.id + 1}`}
                value={names[c.id] ?? ""}
                onChange={(e) => setNames((n) => ({ ...n, [c.id]: e.target.value }))}
              />
              <button aria-label={`${S.clusters.create} ${c.id + 1}`} onClick={() => create(c)}>
                {S.clusters.create}
              </button>
            </div>
          </li>
        ))}
      </ul>
    </section>
  );
}
