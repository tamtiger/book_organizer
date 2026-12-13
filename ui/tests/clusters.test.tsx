import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { App } from "../src/App";
import type { Api } from "../src/api";
import type { ClassificationReportDto, ClustersDto } from "../src/types";
import { makeApi } from "./fakes";

const CLUSTERS: ClustersDto = {
  considered: 9,
  skipped: 2,
  clusters: [
    { id: 0, keywords: ["nấu", "ăn"], size: 4, samples: ["Nấu ăn ngon", "Món ăn Việt"], fileIds: [1, 2, 3, 4] },
    { id: 1, keywords: ["lập", "trình"], size: 3, samples: ["Lập trình Rust"], fileIds: [5, 6, 7] },
  ],
};

const REPORT: ClassificationReportDto = {
  labelled: 20,
  topicsWithExamples: 3,
  predicted: 10,
  correct: 9,
  accuracy: 0.9,
  coverage: 0.5,
  byLevel: {},
};

async function open(over: Partial<Api> = {}) {
  const api = makeApi({ clusters: async () => CLUSTERS, classificationReport: async () => REPORT, ...over });
  const user = userEvent.setup();
  render(<App api={api} />);
  await user.click(screen.getByRole("button", { name: "Phân loại" }));
  await user.click(await screen.findByRole("button", { name: "Nhóm tự động" }));
  await screen.findByText("Nấu ăn ngon");
  return { api, user };
}

describe("Nhóm tự động", () => {
  it("shows groups with keywords, samples, scope note and the measured accuracy", async () => {
    await open();
    expect(screen.getByText("nấu, ăn")).toBeInTheDocument();
    expect(screen.getByText("4 sách")).toBeInTheDocument();
    expect(screen.getByText(/Đã xét 9 sách chưa có chủ đề; còn 2 sách chưa xét/)).toBeInTheDocument();
    expect(screen.getByText("Thử trên 20 sách bạn đã gán: 10 sách có gợi ý chắc chắn, đúng 90%, phủ 50%.")).toBeInTheDocument();
  });

  it("names a group, creates the topic and assigns every book of the group", async () => {
    const addTopic = vi.fn(async (name: string) => ({ id: 42, name, parentId: null, keywords: [], count: 0 }));
    const assign = vi.fn(async (r: { fileIds: number[] }) => ({ assigned: r.fileIds.length, rulesAdded: 0 }));
    const clusters = vi.fn(async () => CLUSTERS);
    const { user } = await open({ addTopic: addTopic as never, assign, clusters });
    const input = screen.getByLabelText("Tên chủ đề 1");
    expect(input).toHaveValue("nấu ăn");
    await user.clear(input);
    await user.type(input, "Ẩm thực");
    await user.click(screen.getByRole("button", { name: "Tạo chủ đề và gán 1" }));
    expect(addTopic).toHaveBeenCalledWith("Ẩm thực", null);
    expect(assign).toHaveBeenCalledWith({ fileIds: [1, 2, 3, 4], topicId: 42 });
    expect(await screen.findByText("Đã gán 4 sách vào “Ẩm thực”.")).toBeInTheDocument();
    expect(clusters.mock.calls.length).toBeGreaterThanOrEqual(2); // reloaded after assigning
  });

  it("refuses an empty name without calling the backend", async () => {
    const addTopic = vi.fn();
    const { user } = await open({ addTopic: addTopic as never });
    await user.clear(screen.getByLabelText("Tên chủ đề 2"));
    await user.click(screen.getByRole("button", { name: "Tạo chủ đề và gán 2" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("Hãy nhập tên chủ đề cho nhóm.");
    expect(addTopic).not.toHaveBeenCalled();
  });

  it("explains when there is nothing to show yet", async () => {
    const api = makeApi({
      clusters: async () => ({ clusters: [], considered: 0, skipped: 0 }),
      classificationReport: async () => ({ ...REPORT, labelled: 0, predicted: 0, correct: 0, accuracy: null, coverage: null }),
    });
    const user = userEvent.setup();
    render(<App api={api} />);
    await user.click(screen.getByRole("button", { name: "Phân loại" }));
    await user.click(await screen.findByRole("button", { name: "Nhóm tự động" }));
    expect(await screen.findByText(/Chưa có nhóm nào/)).toBeInTheDocument();
    expect(screen.getByText(/Chưa đủ dữ liệu/)).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Ẩn nhóm tự động" }));
    expect(screen.queryByText(/Chưa có nhóm nào/)).not.toBeInTheDocument();
  });
});
