import { expect, test } from "@playwright/test";

// Runs against the production build served with the app's Content Security Policy
// (tests/support/csp-server.mjs) and fails on any violation.
test("the interface works under the strict Content Security Policy", async ({ page }) => {
  const violations: string[] = [];
  page.on("console", (m) => {
    if (/Content Security Policy/i.test(m.text())) violations.push(m.text());
  });
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "soft" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
    document.addEventListener("securitypolicyviolation", (e) => console.error(`Content Security Policy: ${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.goto("/");
  await expect(page.getByText("Accounts", { exact: true }).first()).toBeVisible();
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
  for (const name of ["History", "Branches", "Pull requests", "Settings"]) {
    const b = page.getByRole("button", { name, exact: true }).first();
    if (await b.isVisible()) await b.click();
  }
  await page.waitForTimeout(500);
  expect(violations).toEqual([]);
});
