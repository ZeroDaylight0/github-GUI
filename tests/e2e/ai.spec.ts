import { expect, test, type Page } from "@playwright/test";

async function start(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
  });
  await page.goto("/");
}

async function openAiSettings(page: Page) {
  await page.getByRole("button", { name: "Settings (Ctrl+,)" }).click();
  await page.getByRole("button", { name: "AI", exact: true }).click();
}

test("choosing a provider fills its address; a key loads the models", async ({ page }) => {
  await start(page);
  await openAiSettings(page);

  await page.getByRole("radio", { name: /Google Gemini/ }).click();
  await expect(page.getByText("https://generativelanguage.googleapis.com/v1beta/openai")).toBeVisible();
  await expect(page.getByText("Paste a key to load the models")).toBeVisible();

  await page.getByLabel("API key", { exact: true }).fill("demo-key");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await expect(page.getByText("Saved in the keychain")).toBeVisible();
  // The newest model is picked by itself.
  await expect(page.getByText("Ready: Google Gemini, demo-gemini-pro")).toBeVisible();

  const picker = page.getByRole("combobox", { name: "Model" });
  await picker.click();
  await picker.fill("flash");
  await page.getByRole("option", { name: /demo-gemini-flash/ }).click();
  await expect(page.getByText("Ready: Google Gemini, demo-gemini-flash")).toBeVisible();

  // Local servers need no key and their address can be changed.
  await page.getByRole("radio", { name: /Ollama/ }).click();
  await expect(page.getByLabel("Address")).toHaveValue("http://localhost:11434/v1");
  await expect(page.getByText(/Ready: Ollama/)).toBeVisible();

  // Back on Gemini, the chosen model is remembered.
  await page.getByRole("radio", { name: /Google Gemini/ }).click();
  await expect(page.getByText("Ready: Google Gemini, demo-gemini-flash")).toBeVisible();
});

test("a model typed by hand can be used", async ({ page }) => {
  await start(page);
  await openAiSettings(page);
  await page.getByRole("radio", { name: /OpenAI-compatible/ }).click();
  await page.getByLabel("Address").fill("http://localhost:8080/v1");
  await page.getByLabel("Address").press("Enter");
  const picker = page.getByRole("combobox", { name: "Model" });
  await picker.click();
  await picker.fill("my-finetune");
  await picker.press("ArrowDown");
  await page.getByRole("option", { name: "Use “my-finetune”" }).click();
  await expect(page.getByText("Ready: OpenAI-compatible, my-finetune")).toBeVisible();
});
