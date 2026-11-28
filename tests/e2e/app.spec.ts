import { expect, test, type Page } from "@playwright/test";

async function start(page: Page, mode: "simple" | "advanced" = "simple") {
  await page.addInitScript((mode) => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode, notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
  }, mode);
  await page.goto("/");
}

async function openProject(page: Page) {
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
}

test("start screen shows accounts, Git and recent projects", async ({ page }) => {
  await start(page);
  await expect(page.getByText("Accounts", { exact: true }).first()).toBeVisible();
  await expect(page.getByText("acme-dev").first()).toBeVisible();
  await expect(page.getByText("2.47.1").first()).toBeVisible();
  await expect(page.locator(".recent-open")).toHaveCount(1);
});

test("commit ticked files and undo the commit", async ({ page }) => {
  await start(page);
  await openProject(page);
  await page.getByPlaceholder("feat: …").fill("feat: orders endpoint");
  await page.getByRole("button", { name: /^Commit$/ }).click();
  await expect(page.getByText("Committed").first()).toBeVisible();
  await page.getByRole("button", { name: "Undo commit" }).first().click();
  await expect(page.getByText("Commit undone").first()).toBeVisible();
});

test("drag files into a queued commit", async ({ page }) => {
  await start(page);
  await openProject(page);
  await page.getByRole("button", { name: "Separate commits" }).click();
  await page.getByRole("checkbox", { name: "src/server.ts", exact: true }).check();
  await page.getByPlaceholder("feat: …").fill("feat: server limits");
  await page.getByRole("button", { name: /Add commit/ }).click();
  const queued = page.locator(".group").first();
  await expect(queued).toBeVisible();

  const row = page.getByRole("button", { name: "users.ts", exact: true });
  const from = (await row.boundingBox())!;
  const to = (await queued.boundingBox())!;
  await page.mouse.move(from.x + 10, from.y + from.height / 2);
  await page.mouse.down();
  await page.mouse.move(from.x + 20, from.y + 20, { steps: 4 });
  await page.mouse.move(to.x + to.width / 2, to.y + to.height / 2, { steps: 12 });
  await page.mouse.up();
  await expect(queued.locator(".file-chip")).toHaveCount(2);
});

test("push is refused while behind, pull then push works", async ({ page }) => {
  await start(page);
  await openProject(page);
  await page.getByRole("button", { name: /^Push/ }).click();
  await expect(page.getByText("Push failed")).toBeVisible();
  await page.getByRole("button", { name: /^Pull/ }).click();
  await expect(page.getByText("Pulled", { exact: true })).toBeVisible();
  await page.getByRole("button", { name: /^Push/ }).click();
  await expect(page.getByText("Pushed", { exact: true })).toBeVisible();
});

test("pull requests open in the app with review actions", async ({ page }) => {
  await start(page, "advanced");
  await openProject(page);
  await page.getByRole("button", { name: "Pull requests", exact: true }).first().click();
  await page.getByText("Card payments via Stripe").first().click();
  await expect(page.getByRole("button", { name: "Approve" })).toBeVisible();
  await expect(page.getByText("src/payments/stripe.ts")).toBeVisible();
});

test("command palette runs commands", async ({ page }) => {
  await start(page);
  await openProject(page);
  await page.evaluate(() => window.dispatchEvent(new KeyboardEvent("keydown", { key: "k", code: "KeyK", ctrlKey: true })));
  await page.keyboard.type("start screen");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Drop a project folder here")).toBeVisible();
});

test("Liquid Glass and a background can be switched on", async ({ page }) => {
  await start(page);
  await page.getByRole("button", { name: "Settings (Ctrl+,)" }).click();
  await page.getByRole("button", { name: "Appearance" }).click();
  await page.getByRole("switch", { name: "Liquid Glass" }).click();
  await expect(page.locator("html")).toHaveClass(/glass/);
  await page.getByRole("button", { name: "Ocean" }).click();
  await expect(page.locator(".bg-image")).toBeVisible();
});

test("pick single lines of a hunk", async ({ page }) => {
  await start(page, "advanced");
  await openProject(page);
  await page.getByRole("button", { name: "server.ts", exact: true }).click();
  const picks = page.getByRole("button", { name: "Pick this line" });
  await picks.nth(0).click();
  await picks.nth(1).click();
  await expect(page.getByRole("button", { name: "Stage 2 lines" })).toBeVisible();
  await page.getByRole("button", { name: "Stage 2 lines" }).click();
  await expect(page.getByText("Part staged").first()).toBeVisible();
});

test("co-authors, starter files and LFS locks", async ({ page }) => {
  await start(page, "advanced");
  await openProject(page);
  await page.getByRole("button", { name: "Co-authors" }).click();
  await page.getByRole("button", { name: /dev-b/ }).click();
  await expect(page.getByRole("button", { name: "Co-authors: 1" })).toBeVisible();

  await page.getByRole("button", { name: "Repository tools", exact: true }).first().click();
  await page.getByRole("button", { name: "Show locks" }).click();
  await expect(page.getByText("design/hero.psd")).toBeVisible();
  await page.getByRole("checkbox", { name: "README.md" }).check();
  await page.getByRole("button", { name: "Add files" }).click();
  await expect(page.getByText("Added README.md").first()).toBeVisible();
});
