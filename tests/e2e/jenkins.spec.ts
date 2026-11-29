import { expect, test } from "@playwright/test";

test("connects and disconnects Jenkins for a repository", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\app", name: "app", openedAt: 1, isRepo: true, branch: "main", changes: 2 }]),
    );
  });
  await page.goto("/");
  await page.locator(".recent-open").first().click();
  await page.getByRole("button", { name: "Repository tools", exact: true }).first().click();

  const card = page.locator("section", { has: page.getByRole("heading", { name: /^Jenkins/ }) });
  const connect = card.getByRole("button", { name: "Connect" });
  await expect(connect).toBeDisabled();

  await card.getByLabel("Job address").fill("ci.example.com/job/app");
  await connect.click();
  await expect(page.getByText(/Paste the job.s address/).first()).toBeVisible();

  await card.getByLabel("Job address").fill("https://ci.example.com/job/app/");
  await card.getByLabel("User").fill("builder");
  await card.getByLabel("API token").fill("secret");
  await connect.click();
  await expect(page.getByText("Jenkins connected").first()).toBeVisible();
  await expect(card.getByText("Connected", { exact: true })).toBeVisible();
  await expect(card.getByLabel("Job address")).toHaveValue("https://ci.example.com/job/app");
  await expect(card.getByLabel("API token")).toHaveValue("");
  await expect(card.getByText(/system keychain/)).toBeVisible();

  await card.getByRole("button", { name: "Disconnect" }).click();
  await expect(page.getByText("Jenkins disconnected").first()).toBeVisible();
  await expect(card.getByLabel("Job address")).toHaveValue("");
});
