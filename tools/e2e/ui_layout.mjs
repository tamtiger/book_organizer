// Screens fit at 900 and 1180 px in both themes, the move preview stays readable, undo tidies up.
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { ALL, ROOT, withApp, writeBooks } from "./ui_harness.mjs";

await withApp("layout", async ({ page, nav, invoke, check, scan, reload, until, books }) => {
  const css = readFileSync(join(ROOT, "ui", "src", "styles.css"), "utf8");
  const hard = css.split("\n").filter((l) => /#[0-9a-fA-F]{3,8}\b|rgba?\(/.test(l) && !/^\s*--/.test(l));
  check(hard.length === 0, `không còn mã màu ngoài khối biến (${hard.length})`);

  const deep = "Kho sach dien tu cua toi/Chuyen nganh cong nghe thong tin/Lap trinh va kien truc phan mem";
  writeBooks(books, {
    [`${deep}/Clean Code A Handbook of Agile Software Craftsmanship (Robert C Martin) 2008.pdf`]: "a",
    [`${deep}/Designing Data Intensive Applications The Big Ideas Behind Reliable Systems.pdf`]: "bb",
    [`${deep}/ban sao.pdf`]: "bb",
    [`Kho/${"Tai_lieu_huong_dan_thiet_lap_moi_truong_phat_trien_va_trien_khai_".repeat(3)}ban_moi.pdf`]: "ccc",
  });
  await scan(4);
  const dest = join(books, "..", "dich");
  mkdirSync(dest, { recursive: true });
  const topic = await invoke("add_topic", { name: "Lập trình", parentId: null });
  const ids = (await invoke("suggestions", { filter: ALL })).items.map((i) => i.fileId);
  await invoke("assign", { request: { fileIds: ids, topicId: topic.id ?? topic } });
  await invoke("save_settings", { settings: { ...(await invoke("get_settings")), destRoot: dest } });
  await reload();

  const shots = join(ROOT, ".harnix", "tmp", "e2e-app", "shots");
  mkdirSync(shots, { recursive: true });
  const overflow = () =>
    page.evaluate(() => {
      const wide = document.documentElement.scrollWidth - document.documentElement.clientWidth;
      const main = document.querySelector(".content");
      return Math.max(wide, main.scrollWidth - main.clientWidth);
    });
  const preview = {
    "Đổi tên": async () => {
      await page.getByRole("button", { name: /Chọn tất cả \d+ file/ }).click();
      await page.getByRole("button", { name: /^Mẫu chuẩn/ }).click();
      await page.getByRole("checkbox", { name: /^Dùng / }).first().waitFor();
    },
    "Phân loại": async () => {
      const picks = page.getByRole("checkbox", { name: /^Chọn .*\.pdf$/ });
      await picks.first().waitFor();
      for (let i = 0; i < (await picks.count()); i++) await picks.nth(i).check();
      await page.getByRole("button", { name: "Xem trước di chuyển" }).click();
      await page.getByRole("checkbox", { name: /^Di chuyển / }).first().waitFor();
    },
    "Trùng lặp": async () => page.getByText("ban sao.pdf").locator("visible=true").first().waitFor(),
  };
  for (const screen of ["Thư mục và quét", "Đổi tên", "Phân loại", "Trùng lặp", "Lịch sử", "Cài đặt"]) {
    await nav(screen);
    await preview[screen]?.();
    if (screen === "Phân loại" || screen === "Trùng lặp") continue; // their layouts are later tasks
    for (const width of [900, 1180]) {
      await page.setViewportSize({ width, height: 800 });
      for (const theme of ["dark", "light"]) {
        await page.evaluate((t) => document.documentElement.setAttribute("data-theme", t), theme);
        await page.waitForTimeout(300); // colours fade between themes
        const over = await overflow();
        check(over <= 0, `${screen} ${width}px ${theme}: không cuộn ngang (${over})`);
        if (over > 0)
          console.log(
            await page.evaluate(() => {
              const edge = document.querySelector(".content").getBoundingClientRect().right;
              return [...document.querySelectorAll(".content *")]
                .filter((e) => e.getBoundingClientRect().right > edge && !e.closest(".table-wrap, .file-list"))
                .slice(0, 6)
                .map((e) => `${e.tagName}.${e.className} ${Math.round(e.getBoundingClientRect().width)}`);
            }),
          );
        await page.screenshot({ path: join(shots, `layout-${screen}-${width}-${theme}.png`) });
      }
    }
  }

  await nav("Phân loại");
  const panel = page.locator(".move-panel");
  for (const width of [900, 1180]) {
    await page.setViewportSize({ width, height: 800 });
    const tall = await panel.evaluate((el) =>
      Math.max(
        ...[...el.querySelectorAll("tbody td .clamp")].map((c) => Math.round(c.clientHeight / parseFloat(getComputedStyle(c).lineHeight))),
      ),
    );
    check(tall <= 3, `bảng di chuyển ${width}px: mỗi ô tối đa 3 dòng (${tall})`);
    const wide = await panel.evaluate((el) => el.scrollWidth - el.clientWidth);
    check(wide <= 0, `bảng di chuyển ${width}px: không cuộn ngang (${wide})`);
    await panel.screenshot({ path: join(shots, `layout-move-${width}.png`) });
  }
  const groups = await page.getByRole("navigation").getByRole("group").evaluateAll((g) => g.map((x) => x.getAttribute("aria-label")));
  check(groups.join(",") === "Chuẩn bị,Dọn dẹp,Hệ thống", `điều hướng theo nhóm (${groups})`);

  await panel.getByRole("checkbox", { name: "Di chuyển ban sao.pdf" }).uncheck();
  await panel.getByRole("button", { name: "Áp dụng di chuyển" }).click();
  await page.getByRole("dialog").getByRole("button", { name: "Xác nhận di chuyển" }).click();
  await panel.getByRole("button", { name: "Hoàn tác lô này" }).waitFor();
  check(existsSync(join(books, deep, "ban sao.pdf")), "file bỏ chọn ở nguyên chỗ");
  check(existsSync(join(dest, "Lập trình")), "file được chọn đã chuyển");
  await nav("Lịch sử");
  await page.getByRole("button", { name: /^Xem file của Lô/ }).first().click();
  await page.locator(".batches table tbody tr").first().waitFor();
  for (const width of [900, 1180]) {
    await page.setViewportSize({ width, height: 800 });
    check((await overflow()) <= 0, `file trong lô ${width}px: không cuộn ngang`);
    await page.locator(".batches table").screenshot({ path: join(shots, `layout-batch-${width}.png`) });
  }
  await nav("Đổi tên");
  await preview["Đổi tên"]();
  await page.setViewportSize({ width: 900, height: 800 });
  await page.locator(".rename table").screenshot({ path: join(shots, "layout-rename-table-900.png") });
  await nav("Phân loại");
  await page.setViewportSize({ width: 1180, height: 800 });
  await page.getByRole("button", { name: "Xem trước di chuyển" }).waitFor();
  await panel.getByRole("button", { name: "Hoàn tác lô này" }).click();
  await until("hoàn tác xong", () => !existsSync(join(dest, "Lập trình")), 20_000).then(
    () => check(true, "hoàn tác dọn thư mục do lô tạo"),
    () => check(false, "hoàn tác dọn thư mục do lô tạo"),
  );
  check(existsSync(dest), "thư mục đích của người dùng còn nguyên");
});
