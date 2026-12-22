// R6 UI: the roots list in Cài đặt with "Quên thư mục này" for offline folders.
import { render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api } from "../src/api";
import type { GroupDto, RootDto } from "../src/types";
import { makeApi, SIMILAR } from "./fakes";

const ROOTS: RootDto[] = [
  { id: 1, path: "D:\\Sach", online: true },
  { id: 2, path: "F:\\Ngoai", online: false },
];

async function open(over: Partial<Api> = {}) {
  const api = makeApi({ listRoots: async () => ROOTS, ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Cài đặt" }));
  await screen.findByText("F:\\Ngoai");
  return { api, user };
}

describe("Thư mục đã quét trong Cài đặt", () => {
  it("lists roots with an offline badge and a forget button only for offline ones", async () => {
    await open();
    const online = screen.getByText("D:\\Sach").closest("li") as HTMLElement;
    const offline = screen.getByText("F:\\Ngoai").closest("li") as HTMLElement;
    expect(within(offline).getByText("Không truy cập được")).toBeInTheDocument();
    expect(within(online).queryByText("Không truy cập được")).not.toBeInTheDocument();
    expect(within(offline).getByRole("button", { name: /Quên thư mục này/ })).toBeInTheDocument();
    expect(within(online).queryByRole("button")).not.toBeInTheDocument();
  });

  it("asks first, says files are untouched, and does nothing when cancelled", async () => {
    const forgetRoot = vi.fn(async () => {});
    const { user } = await open({ forgetRoot });
    await user.click(screen.getByRole("button", { name: /Quên thư mục này/ }));
    const dialog = screen.getByRole("dialog");
    expect(dialog).toHaveTextContent("File trên đĩa không bị đụng tới");
    expect(forgetRoot).not.toHaveBeenCalled();
    await user.click(within(dialog).getByRole("button", { name: "Giữ lại" }));
    expect(forgetRoot).not.toHaveBeenCalled();
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("forgets the root, then reloads the roots and marks the groups stale", async () => {
    let roots = ROOTS;
    const listRoots = vi.fn(async () => roots);
    const forgetRoot = vi.fn(async () => {
      roots = ROOTS.slice(0, 1);
    });
    const similarGroups = vi.fn(async () => ({ groups: SIMILAR, dismissed: [], comparisons: 5, skippedBlocks: 0, skippedFiles: 0 }));
    const { user } = await open({ listRoots, forgetRoot, similarGroups });
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
    await waitFor(() => expect(similarGroups).toHaveBeenCalledTimes(1));
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    await user.click(await screen.findByRole("button", { name: /Quên thư mục này/ }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Quên thư mục" }));
    expect(forgetRoot).toHaveBeenCalledWith(2);
    await waitFor(() => expect(screen.queryByText("F:\\Ngoai")).not.toBeInTheDocument());
    expect(listRoots).toHaveBeenCalledTimes(4); // start-up, open, reopen, after forget
    expect(similarGroups).toHaveBeenCalledTimes(1);
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Nghi trùng" }));
    await waitFor(() => expect(similarGroups).toHaveBeenCalledTimes(2));
  });

  it("shows root_online next to the control and keeps the root", async () => {
    const forgetRoot = vi.fn(async () => {
      throw { code: "root_online", message: "online" };
    });
    const { user } = await open({ forgetRoot });
    await user.click(screen.getByRole("button", { name: /Quên thư mục này/ }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Quên thư mục" }));
    const li = screen.getByText("F:\\Ngoai").closest("li") as HTMLElement;
    expect(await within(li).findByRole("alert")).toHaveTextContent("Thư mục này đang truy cập được nên không thể quên.");
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("reports another error through the shared error banner", async () => {
    const forgetRoot = vi.fn(async () => {
      throw { code: "io", message: "lỗi đĩa" };
    });
    const { user } = await open({ forgetRoot });
    await user.click(screen.getByRole("button", { name: /Quên thư mục này/ }));
    await user.click(within(screen.getByRole("dialog")).getByRole("button", { name: "Quên thư mục" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("lỗi đĩa");
  });
});

describe("Khởi động lại ứng dụng", () => {
  const scanned = { roots: ["D:\\Sach", "F:\\Ngoai"], excludes: ["*.tmp"] };
  const member = (id: number, path: string) => ({ id, path, size: 10, mtimeSecs: 0, volumeId: null, ext: "pdf" });
  const group: GroupDto = {
    id: "g1",
    size: 10,
    members: [member(11, "D:\\Sach\\a.pdf"), member(12, "D:\\Sach\\b.pdf")],
    keepIndex: 0, nameWarning: false,
    keepReason: "",
    keepDetails: [],
    reclaimableByVolume: {},
    reclaimableBytes: 10,
  };

  it("lists the folders of the last scan, marks the unreachable one, and can scan at once", async () => {
    const scanStart = vi.fn(async () => {});
    const api = makeApi({ lastScan: async () => scanned, listRoots: async () => ROOTS, scanStart });
    const user = userEvent.setup();
    render(<App api={api} />);
    const list = (await screen.findByText("D:\\Sach")).closest("ul") as HTMLElement;
    const offline = within(list).getByText("F:\\Ngoai").closest("li") as HTMLElement;
    await waitFor(() => expect(within(offline).getByText("Không truy cập được")).toBeInTheDocument());
    await user.click(screen.getByRole("button", { name: "Bắt đầu quét" }));
    expect(scanStart).toHaveBeenCalledWith(scanned.roots, scanned.excludes);
  });

  it("loads the duplicate groups with the default marks", async () => {
    const groups = vi.fn(async () => [group]);
    const api = makeApi({ lastScan: async () => scanned, groups });
    const user = userEvent.setup();
    render(<App api={api} />);
    await waitFor(() => expect(groups).toHaveBeenCalled());
    await user.click(screen.getByRole("button", { name: "Trùng lặp" }));
    await user.click(screen.getByRole("button", { name: "Giống hệt" }));
    expect(await screen.findByText("D:\\Sach\\b.pdf")).toBeInTheDocument();
  });

  it("asks for no groups before anything was ever scanned", async () => {
    const groups = vi.fn(async () => []);
    const lastScan = vi.fn(async () => ({ roots: [], excludes: [] }));
    render(<App api={makeApi({ lastScan, groups })} />);
    await waitFor(() => expect(lastScan).toHaveBeenCalled());
    expect(groups).not.toHaveBeenCalled();
  });
});
