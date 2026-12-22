// The classification screen: three columns, eight books in view, "Đúng", keyboard, 100 rows a page.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { ALL, ROOT, withApp, writeBooks } from "./ui_harness.mjs";

await withApp("organize", async ({ page, nav, invoke, check, scan, reload, until, books }) => {
  const files = {};
  for (let i = 1; i <= 120; i++) files[`Sach/Lap trinh Python tap ${String(i).padStart(3, "0")}.pdf`] = `b${i}`;
  writeBooks(books, files);
  await scan(120);
  await invoke("apply_template");
  await reload();
  const shots = join(ROOT, ".harnix", "tmp", "e2e-app", "shots");
  mkdirSync(shots, { recursive: true });

  /** Book rows whose top and bottom are both inside the window and the list. */
  const inView = () =>
    page.evaluate(() => {
      const list = document.querySelector(".book-list").getBoundingClientRect();
      return [...document.querySelectorAll(".book-list tbody tr")].filter((r) => {
        const b = r.getBoundingClientRect();
        return b.top >= list.top && b.bottom <= Math.min(list.bottom, window.innerHeight) + 1;
      }).length;
    });

  for (const width of [1180, 900]) {
    await page.setViewportSize({ width, height: 800 });
    await reload();
    await nav("Phân loại");
    await page.locator(".book-list tbody tr").first().waitFor();
    check((await page.locator(".book-list tbody tr").count()) === 100, `${width}px: không quá 100 dòng trong DOM`);
    const tree = page.getByRole("complementary", { name: "Chủ đề" });
    if (width === 1180) {
      check(await tree.isVisible(), "1180px: thấy cây chủ đề");
      check(await page.getByRole("region", { name: "Chi tiết sách" }).isVisible(), "1180px: thấy khung chi tiết");
    } else {
      check(!(await tree.isVisible()), "900px: cây chủ đề đóng khi mở màn");
    }
    await page.screenshot({ path: join(shots, `organize-${width}.png`) });
    const rows = await inView();
    check(rows >= (width === 1180 ? 8 : 1), `${width}px: số sách thấy ngay (${rows})`);
    const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    check(wide <= 0, `${width}px: không cuộn ngang (${wide})`);
    if (width === 900) {
      await page.getByRole("button", { name: "Chủ đề", exact: true }).click();
      check(await tree.isVisible(), "900px: cây chủ đề mở bằng nút");
    }
  }

  await page.setViewportSize({ width: 1180, height: 800 });
  await reload();
  await nav("Phân loại");
  const titles = page.locator("button.book-title");
  await titles.first().focus();
  await page.keyboard.press("ArrowDown");
  check(await titles.nth(1).evaluate((b) => b === document.activeElement), "mũi tên chuyển dòng");
  check((await titles.nth(1).evaluate((b) => getComputedStyle(b).outlineStyle)) !== "none", "thấy vòng focus");
  check(await page.getByRole("region", { name: "Chi tiết sách" }).locator("ul.reasons li").first().isVisible(), "thấy lý do gợi ý");
  await page.keyboard.press("Space");
  await page.keyboard.press("Tab");
  const second = await titles.nth(1).textContent();
  await page.keyboard.press("Enter");
  const isYours = async () => (await invoke("suggestions", { filter: ALL })).items.find((i) => i.title === second || i.path.includes(second))?.source === "manual";
  await until("gán bằng bàn phím", isYours, 20_000).then(
    () => check(true, "nhận gợi ý chỉ bằng bàn phím"),
    () => check(false, "nhận gợi ý chỉ bằng bàn phím"),
  );
  await page.getByRole("checkbox", { name: /^Chọn .*tap 005\.pdf$/ }).check();
  await page.getByRole("button", { name: "Trang sau" }).click();
  await page.getByText("Trang 2/2 (120 dòng)").waitFor();
  const paged = await until("trang 2", async () => (await page.locator(".book-list tbody tr").count()) === 20, 10_000).then(() => true, () => false);
  check(paged, "trang 2 có 20 dòng");
  check(await page.getByText("1 đã chọn").isVisible().catch(() => false) || (await page.locator(".bar > span").first().textContent()).includes("1"), "lựa chọn giữ qua trang");
});
