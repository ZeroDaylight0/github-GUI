import { readFileSync, writeFileSync } from "node:fs";
import { expect, test } from "@playwright/test";

// Times the interface on a real repository's file list (for example Chromium's 480 000
// paths) in the production build. BENCH_FILES is `git ls-files` output; BENCH_OUT receives
// the timings as JSON. Skipped when BENCH_FILES is not set.
const source = process.env.BENCH_FILES;
const label = process.env.BENCH_LABEL ?? "repository";

test("interface timings on a real repository", async ({ page }) => {
  test.skip(!source, "BENCH_FILES not set");
  const text = readFileSync(source!, "utf8");
  const count = text.split("\n").filter(Boolean).length;
  await page.route("**/bench-files.txt", (r) => r.fulfill({ status: 200, contentType: "text/plain", body: text }));
  await page.addInitScript(
    ({ count }) => {
      localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "simple", notifySound: "off", showUnchanged: true }));
      localStorage.setItem("grafit.demo.large", String(count));
      localStorage.setItem("grafit.demo.filesUrl", "/bench-files.txt");
      localStorage.setItem("grafit.recent.v1", JSON.stringify([{ path: "/bench/repo", name: "repo", openedAt: 1, isRepo: true, branch: "main", changes: 0 }]));
    },
    { count },
  );
  await page.goto("/");
  const ms = async (run: () => Promise<unknown>) => {
    const t = Date.now();
    await run();
    return Date.now() - t;
  };

  const openMs = await ms(async () => {
    await page.locator(".recent-open").first().click();
    await expect(page.locator(".rows .vr-row").first()).toBeVisible({ timeout: 120_000 });
  });
  const flatMs = await ms(async () => {
    await page.locator("label.sort select").selectOption("name");
    await expect(page.locator(".rows .vr-row").first()).toBeVisible({ timeout: 60_000 });
  });
  const rows = await page.locator(".rows .vr-row").count();
  const list = page.locator(".rows .vr");
  const scrollMs = await ms(async () => {
    for (let i = 1; i <= 20; i++) await list.evaluate((el, f) => (el.scrollTop = el.scrollHeight * f), i / 20);
    await expect(page.locator(".rows .vr-row").last()).toBeVisible();
  });
  const search = page.getByPlaceholder(/Search/).first();
  const searchMs = await ms(async () => {
    await search.fill("readme");
    await expect(page.locator(".rows .vr-row").first()).toBeVisible({ timeout: 60_000 });
  });
  const heapMb = await page.evaluate(() => {
    const m = (performance as unknown as { memory?: { usedJSHeapSize: number } }).memory;
    return m ? Math.round(m.usedJSHeapSize / 1048576) : null;
  });
  const result = { label, files: count, openMs, flatListMs: flatMs, scroll20JumpsMs: scrollMs, searchMs, renderedRows: rows, jsHeapMb: heapMb };
  console.log(JSON.stringify(result));
  if (process.env.BENCH_OUT) writeFileSync(process.env.BENCH_OUT, JSON.stringify(result, null, 2));
  expect(rows).toBeLessThan(200);
});
