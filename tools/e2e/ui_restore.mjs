// Restarting the app keeps the scanned folders and the duplicate groups.
import { rmSync } from "node:fs";
import { join } from "node:path";
import { withApp, writeBooks } from "./ui_harness.mjs";

await withApp("restore", async ({ page, nav, invoke, check, until, books, restart }) => {
  writeBooks(books, { "A/mot.pdf": "same", "A/hai.pdf": "same", "B/khac.pdf": "other" });
  const folders = [join(books, "A"), join(books, "B")];
  await invoke("scan_start", { roots: folders, excludes: [] });
  await until("quét xong", async () => (await invoke("groups")).length === 1, 60_000);

  rmSync(folders[1], { recursive: true, force: true });
  page = await restart();
  const scan = page.locator(".scan-screen");
  for (const folder of folders) {
    const shown = await scan.getByText(folder, { exact: true }).waitFor().then(() => true, () => false);
    check(shown, `liệt kê lại thư mục ${folder.slice(-1)}`);
  }
  check(await scan.getByRole("button", { name: "Bắt đầu quét" }).isEnabled(), "quét lại được ngay");
  await page.getByRole("navigation").getByRole("button", { name: "Nhóm trùng", exact: true }).click();
  await page.getByText("hai.pdf").first().waitFor();
  check((await page.getByRole("checkbox", { checked: true }).count()) >= 1, "nhóm trùng hiện lại với lựa chọn mặc định");
});
