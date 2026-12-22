// One "Trùng lặp" screen: 20 groups a page, dismiss and restore, a warning for part numbers,
// apply from the plan view and undo from History.
import { existsSync } from "node:fs";
import { join } from "node:path";
import { withApp, writeBooks } from "./ui_harness.mjs";

await withApp("duplicates", async ({ page, nav, invoke, check, scan, reload, until, books }) => {
  const files = { "A/copy.pdf": "identical", "A/copy (1).pdf": "identical", "B/Giao trinh (Phan 6).pdf": "same part", "B/Giao trinh (Phan 7).pdf": "same part" };
  const letters = "abcdefghijklmnopqrstuvwxy";
  for (const l of letters) {
    files[`C/quyen ${l}${l}${l} hay.epub`] = `e-${l}`;
    files[`C/quyen ${l}${l}${l} hay.mobi`] = `mobi-${l}`;
  }
  writeBooks(books, files);
  await scan(54);
  await reload();
  const view = (name) => page.getByRole("group", { name: "Trùng lặp" }).getByRole("button", { name, exact: true }).click();
  await nav("Trùng lặp");

  await page.getByText(/tên ghi khác số tập hoặc phần/).waitFor();
  const part = page.getByRole("checkbox", { name: /^Bỏ bản này: .*Phan/ });
  check((await part.count()) === 2 && !(await part.first().isChecked()) && !(await part.nth(1).isChecked()), "khác số phần: cảnh báo và không chọn sẵn");

  await view("Nghi trùng");
  const dismiss = page.getByRole("button", { name: "Không phải trùng" });
  await dismiss.first().waitFor();
  check((await dismiss.count()) === 20, "20 nhóm mỗi trang");
  check(await page.getByText("Trang 1/2 (25 dòng)").isVisible(), "có phân trang");
  await dismiss.first().click();
  await page.getByRole("button", { name: "Đã bỏ qua (1)" }).click();
  await page.getByRole("button", { name: "Khôi phục nhóm" }).click();
  await until("khôi phục", async () => (await invoke("similar_groups")).groups.length === 25).then(
    () => check(true, "khôi phục nhóm đã bỏ qua"),
    () => check(false, "khôi phục nhóm đã bỏ qua"),
  );

  const copies = [join(books, "A", "copy.pdf"), join(books, "A", "copy (1).pdf")];
  await view("Kế hoạch");
  await page.getByRole("button", { name: "Áp dụng" }).click();
  await page.getByRole("dialog").getByRole("button", { name: /^Xác nhận|^Chuyển/ }).click();
  await until("áp dụng", () => copies.filter(existsSync).length === 1, 30_000).then(
    () => check(true, "áp dụng sau xác nhận"),
    () => check(false, "áp dụng sau xác nhận"),
  );
  check(existsSync(join(books, "B", "Giao trinh (Phan 6).pdf")) && existsSync(join(books, "B", "Giao trinh (Phan 7).pdf")), "nhóm có cảnh báo không bị đụng");
  await nav("Lịch sử");
  await page.getByRole("button", { name: "Hoàn tác" }).first().click();
  const dialog = page.getByRole("dialog");
  if (await dialog.isVisible().catch(() => false)) await dialog.getByRole("button", { name: "Hoàn tác" }).click();
  await until("hoàn tác", () => copies.every(existsSync), 30_000).then(
    () => check(true, "hoàn tác trong Lịch sử"),
    () => check(false, "hoàn tác trong Lịch sử"),
  );
});
