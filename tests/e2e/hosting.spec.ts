import { expect, test } from "@playwright/test";

test("CI run opens its job logs inside the app", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
  });
  await page.goto("/");
  await page.locator(".recent-open").first().click();
  await page.getByRole("button", { name: "Actions", exact: true }).first().click();
  await page.getByText("Merge pull request #41").click();
  const dialog = page.getByRole("dialog", { name: "Job logs" });
  await expect(dialog).toBeVisible();
  // The failed job is picked first and its error line is highlighted.
  await expect(dialog.locator(".ll.bad").first()).toContainText("FAIL");
  await dialog.getByLabel("Only errors").check();
  await expect(dialog.locator(".ll")).toHaveCount(3);
  await dialog.getByLabel("Only errors").uncheck();
  await dialog.getByRole("button", { name: /build/ }).click();
  await expect(dialog.getByText("Tests: 48 passed")).toBeVisible();
});
