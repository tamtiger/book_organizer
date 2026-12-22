import { S } from "../strings";

/** Previous/next over `total` rows; nothing is shown when they fit on one page. */
export function Pager({ page, pages, total, onPage }: { page: number; pages: number; total: number; onPage: (p: number) => void }) {
  if (pages <= 1) return null;
  return (
    <div className="row pager">
      <button disabled={page === 0} onClick={() => onPage(page - 1)}>
        {S.pager.prev}
      </button>
      <span className="note">{S.pager.at(page + 1, pages, total)}</span>
      <button disabled={page >= pages - 1} onClick={() => onPage(page + 1)}>
        {S.pager.next}
      </button>
    </div>
  );
}
