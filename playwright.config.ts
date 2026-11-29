import { defineConfig } from "@playwright/test";

// End-to-end tests run the real interface in Chromium with the built-in demo backend.
// The "csp" project loads the production build under the app's Content Security Policy.
export default defineConfig({
  testDir: "tests/e2e",
  timeout: 30_000,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? "github" : "list",
  use: {
    baseURL: "http://127.0.0.1:4173",
    viewport: { width: 1280, height: 800 },
    trace: "off",
    // A preinstalled Chromium can be used instead of the one Playwright downloads.
    launchOptions: process.env.PW_CHROMIUM_PATH ? { executablePath: process.env.PW_CHROMIUM_PATH } : {},
  },
  projects: [
    { name: "app", testIgnore: /csp\.spec\.ts/ },
    { name: "csp", testMatch: /csp\.spec\.ts/, use: { baseURL: "http://127.0.0.1:4174" } },
  ],
  webServer: [
    {
      command: "npm run dev -- --port 4173 --strictPort",
      url: "http://127.0.0.1:4173",
      reuseExistingServer: !process.env.CI,
      timeout: 120_000,
    },
    {
      command: "npm run build && node tests/support/csp-server.mjs 4174",
      url: "http://127.0.0.1:4174",
      reuseExistingServer: !process.env.CI,
      timeout: 180_000,
    },
  ],
});
