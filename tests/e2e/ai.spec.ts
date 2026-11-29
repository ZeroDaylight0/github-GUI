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

async function openWithLocalModel(page: Page) {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.ai.v1", JSON.stringify({ provider: "ollama", models: { ollama: "llama-demo:8b" }, baseUrls: {}, shareContext: true, panelOpen: false, panelWidth: 380 }));
  });
  await start(page);
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
}

test("the chat opens from the toolbar, streams an answer and fills the commit message", async ({ page }) => {
  await openWithLocalModel(page);
  const main = page.locator(".col").first();
  const before = (await main.boundingBox())!.width;

  await page.getByRole("button", { name: "AI chat" }).click();
  const chat = page.getByRole("complementary", { name: "Assistant" });
  await expect(chat).toBeVisible();
  // The panel takes its width from the interface instead of covering it.
  await expect.poll(async () => (await main.boundingBox())!.width).toBeLessThan(before - 300);
  await expect(chat.getByRole("button", { name: /feature\/payments/ })).toBeVisible();

  await chat.getByRole("button", { name: "Write a commit message for my changes" }).click();
  await expect(chat.getByText("feat(payments): retry failed card charges")).toBeVisible();
  await expect(chat.getByRole("button", { name: "Regenerate" })).toBeVisible();
  await chat.getByRole("button", { name: "Use as commit message" }).click();
  await expect(page.getByText("Commit message filled in").first()).toBeVisible();
  await expect.poll(() => page.evaluate(() => [...document.querySelectorAll("input")].some((i) => i.value === "feat(payments): retry failed card charges"))).toBe(true);

  // Ctrl+L closes it and the interface takes the space back.
  await page.keyboard.press("Control+l");
  await expect(chat).toBeHidden();
});

test("an answer can be stopped and the conversation cleared", async ({ page }) => {
  await openWithLocalModel(page);
  await page.getByRole("button", { name: "AI chat" }).click();
  const chat = page.getByRole("complementary", { name: "Assistant" });
  const box = chat.getByRole("textbox", { name: "Ask about this repository…" });
  await box.fill("Tell me about this panel");
  await box.press("Enter");
  await chat.getByRole("button", { name: "Stop" }).click();
  await expect(chat.getByText("Stopped")).toBeVisible();
  await chat.getByRole("button", { name: "New chat" }).click();
  await expect(chat.getByText("How can I help?")).toBeVisible();
});

test("without a provider the chat points to the settings", async ({ page }) => {
  await start(page);
  await page.locator(".recent-open").first().click();
  await page.getByRole("button", { name: "AI chat" }).click();
  await page.getByRole("button", { name: "Open AI settings" }).click();
  await expect(page.getByRole("radiogroup", { name: "Provider" })).toBeVisible();
});
