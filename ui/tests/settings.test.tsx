import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { App } from "../src/App";
import { makeApi } from "./fakes";

async function openSettings(api = makeApi()) {
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Cài đặt" }));
  await screen.findByRole("heading", { name: "Cài đặt" });
  await screen.findByText("Chưa có thư mục ưu tiên.");
  return { user, api };
}

describe("Cài đặt", () => {
  it("adds a preferred folder through the folder picker and saves it", async () => {
    const { user, api } = await openSettings();
    await user.click(screen.getByRole("button", { name: "Thêm thư mục…" }));
    expect(await screen.findByText("E:\\Kho sach")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByText("Đã lưu")).toBeInTheDocument();
    const saved = api.calls.saveSettings![0]![0] as { preferredRoots: string[] };
    expect(saved.preferredRoots).toEqual(["E:\\Kho sach"]);
  });

  it("removes a folder and reorders formats", async () => {
    const api = makeApi({
      settings: async () => ({ preferredRoots: ["D:\\A", "D:\\B"], formatOrder: ["epub", "pdf", "mobi"], nameThreshold: 0.85, sizePct: 2, maxBlock: 300, thresholdHigh: 0.8, thresholdLow: 0.5, destRoot: "", watchMinutes: 0, scanExtensions: ["pdf"], uncategorizedFolders: [], preferScanNames: true, skipProjectFolders: true, projectFolders: [] }),
    });
    const { user } = await openSettings(api).catch(async () => {
      // this fake has folders, so the empty-text wait above is skipped
      return { user: userEvent.setup(), api };
    });
    await screen.findByText("D:\\A");
    await user.click(screen.getByRole("button", { name: "Bỏ thư mục: D:\\A" }));
    expect(screen.queryByText("D:\\A")).not.toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Đưa xuống: epub" }));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(api.calls.saveSettings).toHaveLength(1));
    const saved = api.calls.saveSettings![0]![0] as { preferredRoots: string[]; formatOrder: string[] };
    expect(saved.formatOrder).toEqual(["pdf", "epub", "mobi"]);
    expect(saved.preferredRoots).toEqual(["D:\\B"]);
  });

  it("edits thresholds and sends the numbers", async () => {
    const { user, api } = await openSettings();
    const field = screen.getByLabelText(/Ngưỡng giống tên/);
    await user.clear(field);
    await user.type(field, "0.9");
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(api.calls.saveSettings).toHaveLength(1));
    expect((api.calls.saveSettings![0]![0] as { nameThreshold: number }).nameThreshold).toBe(0.9);
  });

  it("explains that a preferred folder can be a folder name", async () => {
    await openSettings();
    expect(screen.getByText(/Có thể nhập đường dẫn đầy đủ hoặc tên thư mục/)).toBeInTheDocument();
  });

  it("saves custom uncategorized folders and the scan-name preference", async () => {
    const { user, api } = await openSettings();
    const folders = screen.getByLabelText(/Thư mục chưa phân loại/);
    fireEvent.change(folders, { target: { value: "Selfhelp\nDownloads" } });
    const scan = screen.getByRole("checkbox", { name: /Ưu tiên tên có dấu hiệu bản scan/ });
    expect(scan).toBeChecked();
    await user.click(scan);
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(api.calls.saveSettings).toHaveLength(1));
    const saved = api.calls.saveSettings![0]![0] as { uncategorizedFolders: string[]; preferScanNames: boolean };
    expect(saved.uncategorizedFolders).toEqual(["Selfhelp", "Downloads"]);
    expect(saved.preferScanNames).toBe(false);
  });

  it("saves project-folder skip toggle and folder names", async () => {
    const { user, api } = await openSettings();
    const skip = screen.getByRole("checkbox", { name: /Tự động bỏ qua thư mục dự án/ });
    expect(skip).toBeChecked();
    await user.click(skip);
    const fields = screen.getByLabelText(/Tên thư mục dự án bổ sung/);
    fireEvent.change(fields, { target: { value: "MyProject\nDual-Read" } });
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    await waitFor(() => expect(api.calls.saveSettings).toHaveLength(1));
    const saved = api.calls.saveSettings![0]![0] as { projectFolders: string[]; skipProjectFolders: boolean };
    expect(saved.projectFolders).toEqual(["MyProject", "Dual-Read"]);
    expect(saved.skipProjectFolders).toBe(false);
  });

  it("shows the server message for bad settings and keeps the user's input", async () => {
    const api = makeApi({
      saveSettings: async () => Promise.reject({ code: "bad_settings", message: "Ngưỡng giống tên phải từ 0,5 đến 1." }),
    });
    const { user } = await openSettings(api);
    const field = screen.getByLabelText(/Ngưỡng giống tên/);
    await user.clear(field);
    await user.type(field, "0.2");
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Ngưỡng giống tên phải từ 0,5 đến 1.");
    expect(field).toHaveValue(0.2);
    expect(screen.queryByText("Đã lưu")).not.toBeInTheDocument();
  });
});

describe("Cài đặt: thư mục ưu tiên gõ tay", () => {
  it("adds a typed folder name or path to the list", async () => {
    const saveSettings = vi.fn(async (s) => s);
    const user = userEvent.setup();
    render(<App api={makeApi({ saveSettings })} />);
    await user.click(screen.getByRole("button", { name: "Cài đặt" }));
    const box = await screen.findByLabelText("Tên thư mục hoặc đường dẫn");
    await user.type(box, "  Selfhelp {Enter}");
    await user.type(box, "D:\\Sach\\Chinh");
    await user.click(screen.getByRole("button", { name: "Thêm vào danh sách" }));
    await user.click(screen.getByRole("button", { name: "Lưu" }));
    expect(saveSettings).toHaveBeenCalledWith(expect.objectContaining({ preferredRoots: ["Selfhelp", "D:\\Sach\\Chinh"] }));
  });
});
