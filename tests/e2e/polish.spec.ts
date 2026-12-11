import { expect, test, type Page } from "@playwright/test";

async function start(page: Page, locale: "en" | "ru" = "en", recent = 1, mode: "simple" | "advanced" = "simple") {
  await page.addInitScript(
    ([locale, recent, mode]) => {
      localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale, mode, notifySound: "off", toastSeconds: 2 }));
      const names = ["shop-api", "web-store", "mobile-app", "infra", "docs-site", "analytics", "auth-service"].slice(0, recent as number);
      localStorage.setItem(
        "grafit.recent.v1",
        JSON.stringify(names.map((n, i) => ({ path: `C:\\Projects\\${n}`, name: n, openedAt: Date.now() - i * 3_600_000, isRepo: true, branch: "main", changes: i })))
      );
    },
    [locale, recent, mode] as const,
  );
  await page.goto("/");
}

test("a long recent list can be filtered and Enter opens the first match", async ({ page }) => {
  await start(page, "en", 7);
  const filter = page.getByPlaceholder("Find a project");
  await filter.fill("serv");
  await expect(page.locator(".recent-open")).toHaveCount(1);
  await filter.fill("nothing-like-this");
  await expect(page.getByText("No projects match")).toBeVisible();
  await filter.press("Escape");
  await expect(page.locator(".recent-open")).toHaveCount(7);
  await filter.fill("shop");
  await filter.press("Enter");
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
});

test("a short recent list has no filter", async ({ page }) => {
  await start(page, "en", 2);
  await expect(page.locator(".recent-open")).toHaveCount(2);
  await expect(page.getByPlaceholder("Find a project")).toHaveCount(0);
});

test("an error notification stays while hovered and shows the hint in Russian", async ({ page }) => {
  await start(page, "ru", 1, "advanced");
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
  // The demo branch is behind its remote, so pushing is rejected.
  await page.locator("button.sync.accent").first().click();
  const toast = page.locator(".toast.error");
  await expect(toast).toBeVisible();
  await expect(toast).toContainText("Сначала сделайте Pull");
  await toast.hover();
  // Errors stay at least 9 s; hovered, they must stay longer than that.
  await page.waitForTimeout(10_000);
  await expect(toast).toBeVisible();
  await expect(toast.getByRole("button", { name: "Копировать" })).toBeVisible();
  await toast.getByRole("button", { name: "Закрыть" }).click();
  await expect(toast).toHaveCount(0);
});
