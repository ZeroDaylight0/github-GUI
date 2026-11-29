import { expect, test, type Page } from "@playwright/test";

// The demo backend's stress mode: a monorepo with 300 000 files and 100 000 commits.
const FILES = 300_000;

async function openLarge(page: Page, mode: "simple" | "advanced" = "simple") {
  await page.addInitScript(
    ({ mode, files }) => {
      localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode, notifySound: "off", showUnchanged: true }));
      localStorage.setItem("grafit.demo.large", String(files));
      localStorage.setItem(
        "grafit.recent.v1",
        JSON.stringify([{ path: "C:\\Projects\\monorepo", name: "monorepo", openedAt: 1, isRepo: true, branch: "main", changes: 7 }]),
      );
    },
    { mode, files: FILES },
  );
  await page.goto("/");
  const started = Date.now();
  await page.locator(".recent-open").first().click();
  await expect(page.locator(".vr-row").first()).toBeVisible({ timeout: 20_000 });
  return Date.now() - started;
}

test("300 000 files render only the rows in view", async ({ page }) => {
  const ms = await openLarge(page);
  test.info().annotations.push({ type: "open-300k-files-ms", description: String(ms) });
  // Expand every folder by switching to a flat sorted list, the heaviest case.
  await page.locator("label.sort select").selectOption("name");
  const list = page.locator(".rows .vr");
  await expect(page.locator(".rows .vr-row").first()).toBeVisible();
  const rendered = await page.locator(".rows .vr-row").count();
  expect(rendered).toBeLessThan(150);
  const total = await list.evaluate((el) => el.scrollHeight);
  expect(total).toBeGreaterThan(FILES * 20);
  // Jump to the end: the last rows render.
  await list.evaluate((el) => (el.scrollTop = el.scrollHeight));
  await expect(page.locator(".rows .vr-row").last()).toBeVisible();
  expect(await page.locator(".rows .vr-row").count()).toBeLessThan(150);
});

test("search over 300 000 files answers quickly", async ({ page }) => {
  await openLarge(page);
  const started = Date.now();
  await page.getByPlaceholder("Search files and folders").fill("file-299999.");
  await expect(page.locator(".rows .vr-row")).toHaveCount(1, { timeout: 10_000 });
  test.info().annotations.push({ type: "search-300k-ms", description: String(Date.now() - started) });
});

test("history pages in as it scrolls", async ({ page }) => {
  await openLarge(page, "advanced");
  await page.getByRole("button", { name: "History", exact: true }).first().click();
  const list = page.locator(".list .vr");
  await expect(page.locator(".list .vr-row").first()).toBeVisible();
  const before = await list.evaluate((el) => el.scrollHeight);
  await list.evaluate((el) => (el.scrollTop = el.scrollHeight));
  await expect.poll(() => list.evaluate((el) => el.scrollHeight)).toBeGreaterThan(before);
  expect(await page.locator(".list .vr-row").count()).toBeLessThan(150);
});

test("large repository settings and sparse checkout", async ({ page }) => {
  await openLarge(page, "advanced");
  await page.getByRole("button", { name: "Repository tools", exact: true }).first().click();
  const card = page.locator("section", { has: page.getByRole("heading", { name: "Large repository" }) });
  await expect(card.getByText(/files: this repository is big enough/)).toBeVisible();
  await card.getByRole("button", { name: "Turn on recommended" }).click();
  await card.getByRole("button", { name: "Apply" }).click();
  await expect(page.getByText("Settings saved").first()).toBeVisible();
  await expect(card.getByRole("checkbox", { name: "Commit graph" })).toBeChecked();

  await card.getByRole("button", { name: "Choose folders…" }).click();
  await card.locator(".folders input[type=checkbox]").first().check();
  await card.getByRole("button", { name: "Check out these folders" }).click();
  await expect(page.getByText("Working tree updated").first()).toBeVisible();
  await expect(card.getByText("Everything is checked out")).toHaveCount(0);
});

test("clone options reach the backend", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "simple", notifySound: "off" }));
  });
  await page.goto("/");
  await page.getByText("Options for large repositories").click();
  await page.getByRole("checkbox", { name: "File contents on demand" }).check();
  await page.getByRole("checkbox", { name: "Only recent commits" }).check();
  await page.getByRole("spinbutton", { name: "Commits to fetch" }).fill("50");
  await page.getByPlaceholder("https://github.com/owner/repo").fill("https://github.com/torvalds/linux");
  await page.getByRole("button", { name: "Clone", exact: true }).click();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __lastClone?: unknown }).__lastClone)).toEqual({
    url: "https://github.com/torvalds/linux",
    options: { filter: "blob:none", depth: 50 },
  });
});
