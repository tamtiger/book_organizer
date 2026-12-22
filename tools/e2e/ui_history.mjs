// History tells renames from moves and shows their files, undo asks first, a scan shows how far it
// is, a wrong folder is refused at once, a preferred folder can be typed.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { withApp, writeBooks } from "./ui_harness.mjs";

await withApp("history", async ({ page, nav, invoke, check, reload, until, books }) => {
  const files = {};
  for (let i = 0; i < 1500; i++) files[`Kho/quyen_${String(i).padStart(4, "0")}.pdf`] = `noi dung ${i}`;
  writeBooks(books, files);
  const folder = join(books, "Kho");

  await nav("Thư mục và quét");
  const box = page.getByPlaceholder(/Dán đường dẫn/);
  const add = async (path) => {
    await box.fill(path);
    await box.press("Enter");
  };
  await add(join(books, "khong-co"));
  await page.getByText("Không tìm thấy thư mục này", { exact: false }).waitFor();
  check(true, "đường dẫn không tồn tại bị báo ngay");
  await add(join(folder, "quyen_0000.pdf"));
  await page.getByText("Đây là một file", { exact: false }).waitFor();
  check((await page.locator(".roots li").count()) === 0, "file không vào danh sách");

  await page.evaluate(() => {
    window.__seen = new Set();
    new MutationObserver(() => {
      for (const m of document.querySelector(".progress")?.textContent.matchAll(/[\d.]+ \/ [\d.]+ \(\d+%\)/g) ?? []) window.__seen.add(m[0]);
    }).observe(document.body, { subtree: true, childList: true, characterData: true });
  });
  await add(folder);
  await page.getByRole("button", { name: "Bắt đầu quét" }).click();
  await until("quét xong", () => page.getByRole("button", { name: "Bắt đầu quét" }).isEnabled(), 120_000);
  await page.waitForTimeout(500);
  const seen = await page.evaluate(() => [...window.__seen]);
  check(seen.length > 2, `quét hiện số đã làm trên tổng số (${seen.length} mốc, ví dụ ${seen.at(-1)})`);

  const paths = (await invoke("suggestions", { filter: { level: null, topicId: null, onlyScans: false, onlyNew: false, offset: 0, limit: 3 } })).items.map((i) => i.fileId);
  await invoke("apply_rename", { request: { fileIds: paths, rules: [{ type: "case", mode: "upper" }], excludeIds: [] } });
  const topic = await invoke("add_topic", { name: "Chu de", parentId: null });
  const dest = join(books, "dich");
  await invoke("apply_move", { destRoot: dest, items: [{ fileId: paths[0], topicId: topic.id ?? topic }] });
  await reload();

  await nav("Lịch sử");
  const kinds = await page.locator(".batches header .badge.ext").allTextContents();
  check(kinds.join(",") === "Di chuyển,Đổi tên", `loại lô đúng (${kinds})`);
  await page.getByRole("button", { name: /^Xem file của Lô #1$/ }).click();
  const rows = page.locator(".batches table tbody tr");
  await rows.first().waitFor();
  check((await rows.count()) === 3 && /quyen_\d+\.pdf/.test(await rows.first().textContent()), "thấy file trước, sau và trạng thái");
  await page.getByRole("button", { name: "Hoàn tác Lô #2" }).click();
  check(existsSync(join(dest, "Chu de")), "chưa hoàn tác khi chưa xác nhận");
  await page.getByRole("dialog").getByRole("button", { name: "Hoàn tác" }).click();
  await until("hoàn tác", () => !existsSync(join(dest, "Chu de")), 30_000).then(
    () => check(true, "hoàn tác sau xác nhận"),
    () => check(false, "hoàn tác sau xác nhận"),
  );

  await nav("Cài đặt");
  const typed = page.getByLabel("Tên thư mục hoặc đường dẫn");
  await typed.fill("Selfhelp");
  await typed.press("Enter");
  await page.getByRole("button", { name: "Lưu", exact: true }).click();
  await until("lưu", async () => (await invoke("get_settings")).preferredRoots.includes("Selfhelp"), 20_000).then(
    () => check(true, "gõ được tên thư mục ưu tiên"),
    () => check(false, "gõ được tên thư mục ưu tiên"),
  );
});
