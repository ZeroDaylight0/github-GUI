import { expect, test } from "@playwright/test";

test("proxy sign-in method is saved and needs a proxy", async ({ page }) => {
  await page.addInitScript(() => {
    if (!sessionStorage.getItem("seeded")) {
      localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
      sessionStorage.setItem("seeded", "1");
    }
  });
  await page.goto("/");
  await page.getByRole("button", { name: "Settings (Ctrl+,)" }).click();
  await page.getByRole("button", { name: "Sync and network", exact: true }).click();

  const method = page.getByRole("combobox", { name: "Proxy sign-in" });
  await expect(method).toBeDisabled();
  const proxy = page.getByRole("textbox", { name: "Proxy", exact: true });
  await proxy.fill("http://proxy.corp:8080");
  await proxy.press("Enter");
  await proxy.blur();
  await expect(method).toBeEnabled();
  await method.selectOption({ label: "Kerberos (Negotiate)" });

  const saved = () => page.evaluate(() => JSON.parse(localStorage.getItem("grafit.settings.v1") ?? "{}"));
  await expect.poll(async () => (await saved()).proxyAuth).toBe("negotiate");
  await page.reload();
  await page.getByRole("button", { name: "Settings (Ctrl+,)" }).click();
  await page.getByRole("button", { name: "Sync and network", exact: true }).click();
  await expect(page.getByRole("combobox", { name: "Proxy sign-in" })).toHaveValue("negotiate");
});
