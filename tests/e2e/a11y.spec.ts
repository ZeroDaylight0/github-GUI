import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";

// Automated accessibility checks (WCAG 2.1 A and AA rules from axe-core) on every main screen.
async function start(page: Page, mode: "simple" | "advanced") {
  await page.addInitScript((mode) => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode, notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
  }, mode);
  await page.goto("/");
}

async function audit(page: Page, name: string) {
  await page.waitForTimeout(300);
  const result = await new AxeBuilder({ page }).withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa"]).analyze();
  const issues = result.violations.map((v) => `${v.id} (${v.impact}): ${v.help}\n  ${v.nodes.slice(0, 4).map((n) => n.target.join(" ")).join("\n  ")}`);
  expect(issues, `${name}\n${issues.join("\n")}`).toEqual([]);
}

test("welcome screen", async ({ page }) => {
  await start(page, "simple");
  await audit(page, "welcome");
});

test("simple mode repository", async ({ page }) => {
  await start(page, "simple");
  await page.locator(".recent-open").first().click();
  await expect(page.locator(".vr-row").first()).toBeVisible();
  await audit(page, "simple");
});

test("advanced mode views", async ({ page }) => {
  await start(page, "advanced");
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("button", { name: "Repository tools", exact: true }).first()).toBeVisible();
  await audit(page, "advanced: changes");
  for (const view of ["History", "Branches", "Agent workspaces", "Find the breaking commit", "Recovery points", "Git Doctor", "Repository tools"]) {
    const b = page.getByRole("button", { name: view, exact: true }).first();
    if (await b.count()) {
      await b.click();
      await audit(page, `advanced: ${view}`);
    }
  }
  await page.getByRole("button", { name: "AI chat" }).click();
  await audit(page, "advanced: AI chat");
});

test("settings", async ({ page }) => {
  await start(page, "simple");
  await page.getByRole("button", { name: "Settings (Ctrl+,)" }).click();
  for (const s of ["Appearance", "Sync and network", "AI", "Accounts"]) {
    const b = page.getByRole("button", { name: s, exact: true }).first();
    if (await b.count()) {
      await b.click();
      await audit(page, `settings: ${s}`);
    }
  }
});
