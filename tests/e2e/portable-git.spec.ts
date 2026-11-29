import { expect, test } from "@playwright/test";

test.use({ userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36" });

test("installs a portable Git when none is found on Windows", async ({ page }) => {
  await page.addInitScript(() => {
    if (sessionStorage.getItem("seeded")) return;
    sessionStorage.setItem("seeded", "1");
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "simple", notifySound: "off" }));
    localStorage.setItem("grafit.demo.noGit", "1");
  });
  await page.goto("/");
  await expect(page.getByText("Git is not installed")).toBeVisible();
  await page.getByRole("button", { name: "Install portable Git" }).click();
  await expect(page.getByText("Portable Git installed").first()).toBeVisible();
  await expect(page.locator(".kv", { hasText: "2.47.1.windows.1" })).toBeVisible();
  await expect(page.getByText("bundled with Grafit")).toBeVisible();
});

test("other systems are pointed to the Git download", async ({ browser }) => {
  const ctx = await browser.newContext({ userAgent: "Mozilla/5.0 (X11; Linux x86_64) Chrome/130.0" });
  const page = await ctx.newPage();
  await page.addInitScript(() => localStorage.setItem("grafit.demo.noGit", "1"));
  await page.goto("/");
  await expect(page.getByRole("button", { name: "Download Git" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Install portable Git" })).toHaveCount(0);
  await ctx.close();
});
