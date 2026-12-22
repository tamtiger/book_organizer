// The standard template must not preselect names that come from junk or unrelated titles.
import { ALL, withApp, writeBooks } from "./ui_harness.mjs";

/** A minimal PDF carrying only an embedded title. */
const pdf = (title) =>
  `%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[]/Count 0>>endobj\n3 0 obj<</Title(${title})>>endobj\ntrailer<</Root 1 0 R/Info 3 0 R>>\n%%EOF\n`;

await withApp("rename", async ({ page, nav, invoke, check, scan, reload, until, books }) => {
  writeBooks(books, {
    "Sach/ds ao 2025.pdf": pdf("New Microsoft Excel Worksheet.xlsx"),
    "Sach/khat khao hoc may.pdf": pdf("Grip book vn"),
    "Sach/clean_code.pdf": pdf("Clean Code"),
  });
  await scan(3);
  await reload();
  await nav("Đổi tên");
  await page.getByRole("button", { name: "Chọn tất cả 3 file" }).click();
  await page.getByRole("button", { name: /^Mẫu chuẩn/ }).click();
  const box = (name) => page.getByRole("checkbox", { name: `Dùng ${name}` });
  await box("clean_code.pdf").waitFor();
  check(await box("clean_code.pdf").isChecked(), "tên đúng được chọn sẵn");
  check(!(await box("ds ao 2025.pdf").isChecked()), "tiêu đề rác không được chọn sẵn");
  check(!(await box("khat khao hoc may.pdf").isChecked()), "tiêu đề khác hẳn không được chọn sẵn");
  await page.getByRole("checkbox", { name: "Chỉ hiện dòng cần xem lại" }).check();
  check((await box("clean_code.pdf").count()) === 0, "lọc được dòng cần xem lại");

  check((await page.getByRole("button", { name: "Áp dụng đổi tên" }).isEnabled()), "vẫn áp dụng được dòng tin cậy");
  await page.getByRole("checkbox", { name: "Chỉ hiện dòng cần xem lại" }).uncheck();
  await page.getByRole("button", { name: "Áp dụng đổi tên" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Xác nhận đổi tên" }).click();
  await until("đổi tên xong", async () => (await invoke("suggestions", { filter: ALL })).items.some((i) => i.path.endsWith("Clean Code.pdf")));
  const paths = (await invoke("suggestions", { filter: ALL })).items.map((i) => i.path);
  check(paths.some((p) => p.endsWith("ds ao 2025.pdf")), "file đáng ngờ giữ nguyên tên");
});
