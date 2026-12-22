import { useState, type ReactNode } from "react";
import { Pager } from "./Pager";

export interface Column<T> {
  header: ReactNode;
  cell: (row: T) => ReactNode;
  className?: string;
}

interface Props<T> {
  rows: T[];
  rowKey: (row: T) => string | number;
  columns: Column<T>[];
  pageSize?: number;
}

/** A table that shows one page of its rows. Selection lives with the caller, so it survives paging. */
export function DataTable<T>({ rows, rowKey, columns, pageSize = 100 }: Props<T>) {
  const [asked, setPage] = useState(0);
  const pages = Math.max(1, Math.ceil(rows.length / pageSize));
  const page = Math.min(asked, pages - 1);
  return (
    <>
      <table>
        <thead>
          <tr>
            {columns.map((c, i) => (
              <th key={i} className={c.className}>
                {c.header}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.slice(page * pageSize, (page + 1) * pageSize).map((row) => (
            <tr key={rowKey(row)}>
              {columns.map((c, i) => (
                <td key={i} className={c.className}>
                  {c.cell(row)}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      <Pager page={page} pages={pages} total={rows.length} onPage={setPage} />
    </>
  );
}
