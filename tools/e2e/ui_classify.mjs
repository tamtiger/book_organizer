// The starter topics assign nothing; accepting suggestions asks first, is marked and can be undone.
import { ALL, withApp, writeBooks } from "./ui_harness.mjs";

await withApp("classify", async ({ page, nav, invoke, check, scan, reload, until, books }) => {
  writeBooks(books, { "Sach/Nhap mon Python.pdf": "one", "Sach/Hoc Java co ban.pdf": "two", "Sach/abc xyz.pdf": "three" });
  await scan(3);
  await reload();
  const counts = async () => (await invoke("suggestions", { filter: ALL })).counts;
  const dialog = page.getByRole("dialog");

  await nav("Phân loại");
  await page.getByRole("button", { name: "Dùng bộ chủ đề mẫu" }).click();
  await until("tạo chủ đề", async () => (await invoke("get_topics")).length > 50);
  check((await counts()).assigned === 0, "bộ mẫu không tự gán sách nào");

  const accept = page.getByRole("button", { name: /^Gán gợi ý cho \d+ sách$/ });
  await accept.click();
  check(/2 sách/.test(await dialog.innerText()), "hộp thoại nêu số sách sẽ gán");
  await dialog.getByRole("button", { name: "Hủy" }).click();
  check((await counts()).assigned === 0, "Hủy thì không gán");

  await accept.click();
  await dialog.getByRole("button", { name: "Gán gợi ý" }).click();
  await until("đã gán", async () => (await counts()).assigned === 2);
  const main = page.locator("main");
  await page.getByText("· Tự gán").first().waitFor();
  check(!(await main.innerText()).includes("100%"), "sách tự gán không hiện 100%");
  check((await invoke("classification_report")).labelled === 0, "độ chính xác không tính sách tự gán");

  await page.getByRole("button", { name: "Hoàn tác lần gán này" }).click();
  await until("đã hoàn tác", async () => (await counts()).assigned === 0);
  check(true, "hoàn tác đưa sách về chưa gán");
});
