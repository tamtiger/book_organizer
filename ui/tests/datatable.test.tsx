// The shared paged table: move, rename and plan previews all use it.
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { DataTable } from "../src/ui/DataTable";

const rows = Array.from({ length: 230 }, (_, i) => ({ id: i + 1, name: `dòng ${i + 1}` }));
const table = (list: typeof rows) => (
  <DataTable rows={list} rowKey={(r) => r.id} columns={[{ header: "Tên", cell: (r) => r.name }]} />
);

describe("DataTable", () => {
  it("shows 100 rows a page and moves between pages", async () => {
    const user = userEvent.setup();
    render(table(rows));
    expect(screen.getAllByRole("row")).toHaveLength(101);
    expect(screen.getByText("Trang 1/3 (230 dòng)")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Trang trước" })).toBeDisabled();
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    expect(screen.getByText("dòng 101")).toBeInTheDocument();
    expect(screen.queryByText("dòng 1")).not.toBeInTheDocument();
  });

  it("falls back to the last page when the list shrinks, and hides the pager for one page", async () => {
    const user = userEvent.setup();
    const { rerender } = render(table(rows));
    await user.click(screen.getByRole("button", { name: "Trang sau" }));
    rerender(table(rows.slice(0, 5)));
    expect(screen.getByText("dòng 1")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Trang sau" })).not.toBeInTheDocument();
  });
});
