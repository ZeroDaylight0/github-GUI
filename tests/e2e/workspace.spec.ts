import { expect, test, type Page } from "@playwright/test";

const repos = ["shop-api", "billing", "storefront"].map((name, i) => ({
  path: `C:\\Projects\\${name}`,
  name,
  openedAt: 3 - i,
  isRepo: true,
  branch: "main",
  changes: 0,
}));

async function start(page: Page, extra: object[] = []) {
  await page.addInitScript((list) => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
    localStorage.setItem("grafit.recent.v1", JSON.stringify(list));
  }, [...repos, ...extra]);
  await page.goto("/");
}

async function openFromHome(page: Page, name: string) {
  await page.getByRole("button", { name: "Start screen" }).first().click().catch(() => {});
  await page.locator(".recent-open", { hasText: name }).click();
  await expect(page.getByRole("heading", { name })).toBeVisible();
}

test("repositories open as tabs that switch, reorder and close", async ({ page }) => {
  await start(page);
  await openFromHome(page, "shop-api");
  await openFromHome(page, "billing");
  const tabs = page.getByRole("tablist", { name: "Open repositories" }).getByRole("tab");
  await expect(tabs).toHaveText(["shop-api", "billing"]);
  await expect(tabs.nth(1)).toHaveAttribute("aria-selected", "true");

  await tabs.nth(0).click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
  await page.keyboard.press("Control+Tab");
  await expect(page.getByRole("heading", { name: "billing" })).toBeVisible();

  await page.getByRole("button", { name: "Close billing" }).click();
  await expect(tabs).toHaveText(["shop-api"]);
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();

  // Tabs survive a restart.
  await page.reload();
  await expect(page.getByRole("tablist", { name: "Open repositories" }).getByRole("tab")).toHaveText(["shop-api"]);
});

test("a group pulls all its repositories and reports failures", async ({ page }) => {
  await start(page, [{ path: "C:\\Projects\\offline-tool", name: "offline-tool", openedAt: 0, isRepo: true, branch: "main", changes: 0 }]);
  await page.getByRole("button", { name: "New group" }).click();
  await page.getByLabel("Group name").fill("Backend");
  await page.getByRole("button", { name: "Create group" }).click();
  const add = page.getByRole("combobox", { name: "Add a repository…" });
  for (const r of ["shop-api", "billing", "offline-tool"]) await add.selectOption({ label: r });
  await expect(page.getByText("3 repos")).toBeVisible();

  await page.getByRole("button", { name: "Pull all" }).click();
  await expect(page.getByText("Done: 3 updated")).toBeVisible();
  await page.getByRole("button", { name: "Fetch all" }).click();
  await expect(page.getByText("2 updated, 1 failed. Hover a repository to see why")).toBeVisible();

  await page.getByRole("button", { name: "Open as tabs" }).click();
  await expect(page.getByRole("tablist", { name: "Open repositories" }).getByRole("tab")).toHaveText(["shop-api", "billing", "offline-tool"]);
});
