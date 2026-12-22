// Cancelling a delete or a rename must change nothing in the real app.
import { ALL, withApp, writeBooks } from "./ui_harness.mjs";

await withApp("confirm", async ({ page, nav, invoke, check, scan, reload, until, books, consoleErrors }) => {
  writeBooks(books, { "Ky nang/sach mot.pdf": "one", "Ky nang/sach hai.pdf": "two" });
  await scan(2);
  const topic = await invoke("add_topic", { name: "Chủ đề thử", parentId: null });
  const files = (await invoke("suggestions", { filter: ALL })).items.map((s) => s.fileId);
  await invoke("assign", { request: { fileIds: files, topicId: topic.id, remember: null } });
  await invoke("save_ruleset", { name: "Bộ thử", rules: [{ type: "case", mode: "upper" }] });
  await reload();

  const topics = async () => (await invoke("get_topics")).map((t) => t.name);
  const listed = async () => (await invoke("suggestions", { filter: ALL })).total;
  const dialog = page.getByRole("dialog");

  /** Opens a dialog, checks its text, cancels it with `how` and verifies nothing changed. */
  const cancelled = async (label, open, text, unchanged, how = () => dialog.getByRole("button", { name: "Hủy" }).click()) => {
    await open();
    const shown = await dialog.waitFor({ timeout: 4000 }).then(() => true, () => false);
    check(shown, `${label}: mở hộp thoại`);
    if (shown) {
      check(text.test(await dialog.innerText()), `${label}: hộp thoại nêu đối tượng`);
      await how();
      await dialog.waitFor({ state: "detached" });
    }
    await page.waitForTimeout(500);
    check(await unchanged(), `${label}: hủy thì dữ liệu còn nguyên`);
  };

  await nav("Phân loại");
  const remove = () => page.getByRole("button", { name: "Xóa Chủ đề thử" }).click({ timeout: 4000 });
  await cancelled("Xóa chủ đề", remove, /Chủ đề thử[\s\S]*2 sách|2 sách[\s\S]*Chủ đề thử/, async () => (await topics()).includes("Chủ đề thử"));
  if ((await topics()).includes("Chủ đề thử")) {
    await cancelled("Xóa chủ đề (Escape)", remove, /Chủ đề thử/, async () => (await topics()).includes("Chủ đề thử"), () => page.keyboard.press("Escape"));
    await cancelled("Đổi tên chủ đề", () => page.getByRole("button", { name: "Đổi tên Chủ đề thử" }).click(), /Tên mới/, async () => (await topics()).includes("Chủ đề thử"), async () => {
      await dialog.getByRole("textbox").fill("Tên khác");
      await dialog.getByRole("button", { name: "Hủy" }).click();
    });
  }
  await cancelled("Bỏ thư mục", () => page.getByRole("button", { name: "Bỏ thư mục" }).first().click(), /Ky nang/, async () => (await listed()) === 2);

  await nav("Đổi tên");
  await cancelled("Xóa bộ quy tắc", () => page.getByRole("button", { name: "Xóa bộ Bộ thử" }).click(), /Bộ thử/, async () => (await invoke("get_rulesets")).length === 1);

  // and confirming still works
  await nav("Phân loại");
  if ((await topics()).includes("Chủ đề thử")) {
    await remove();
    await dialog.getByRole("button", { name: "Xóa chủ đề" }).click();
    await until("chủ đề bị xóa", async () => !(await topics()).includes("Chủ đề thử"));
    check(true, "Xóa chủ đề: đồng ý thì xóa");
  }
  check(!consoleErrors.some((e) => e.includes("not allowed")), "không có lỗi quyền dialog trong console");
});
