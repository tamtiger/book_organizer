import { useState } from "react";
import type { Api } from "../api";
import { S } from "../strings";
import type { ScanErrorDto, ScanResultDto } from "../types";

const nf = (n: number) => n.toLocaleString("vi-VN");

/** What the finished scan found, a warning for folders that were unreachable, and the files that failed. */
export function ScanSummary({ api, result, onError, onViewGroups }: { api: Api; result: ScanResultDto; onError: (e: unknown) => void; onViewGroups: () => void }) {
  const [list, setList] = useState<ScanErrorDto[] | null>(null);
  const completed = result.status === "completed";

  const toggle = async () => {
    if (list !== null) return setList(null);
    try {
      setList(await api.scanErrors(50));
    } catch (e) {
      onError(e);
    }
  };

  return (
    <div className="done">
      <div role="status">
        <p>{completed ? S.scan.finished : S.scan.cancelledMsg}</p>
        <dl>
          <dt>{S.scan.seen}</dt>
          <dd>{nf(result.filesSeen)}</dd>
          <dt>{S.scan.errors}</dt>
          <dd>{nf(result.errors)}</dd>
          <dt>{S.scan.summaryCloud}</dt>
          <dd>{nf(result.cloudOnly)}</dd>
          <dt>{S.scan.summaryReparse}</dt>
          <dd>{nf(result.reparse)}</dd>
          {result.skippedProjectDirs > 0 && (
            <>
              <dt>{S.scan.skippedProjects}</dt>
              <dd>{nf(result.skippedProjectDirs)}</dd>
            </>
          )}
        </dl>
        {result.offlineRoots.length > 0 && <p className="warn">{S.scan.offline(result.offlineRoots.join(", "))}</p>}
      </div>
      {result.errors > 0 && <button aria-expanded={list !== null} onClick={toggle}>{list !== null ? S.scan.hideErrors : S.scan.viewErrors}</button>}
      {list !== null &&
        (list.length === 0 ? (
          <p className="note">{S.scan.errorsNone}</p>
        ) : (
          <>
            <h3>{S.scan.errorsTitle}</h3>
            <ul>
              {list.map((e) => (
                <li key={e.path}>
                  <code>{e.path}</code>: {S.scan.errorReason[e.reason] ?? S.scan.errorReason.unreadable}
                </li>
              ))}
            </ul>
          </>
        ))}
      {completed && <button onClick={onViewGroups}>{S.scan.viewGroups}</button>}
    </div>
  );
}
