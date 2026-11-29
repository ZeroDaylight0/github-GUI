import { expect, test, type Page } from "@playwright/test";

// Safe operations, Git Doctor, bisect, task workspaces and the diff viewer.

async function open(page: Page, section?: string) {
  await page.addInitScript(() => {
    localStorage.setItem("grafit.settings.v1", JSON.stringify({ theme: "dark", locale: "en", mode: "advanced", notifySound: "off" }));
    localStorage.setItem(
      "grafit.recent.v1",
      JSON.stringify([{ path: "C:\\Projects\\shop-api", name: "shop-api", openedAt: 1, isRepo: true, branch: "feature/payments", changes: 7 }]),
    );
  });
  await page.goto("/");
  await page.locator(".recent-open").first().click();
  await expect(page.getByRole("heading", { name: "shop-api" })).toBeVisible();
  if (section) await page.getByRole("button", { name: section, exact: true }).click();
}

async function hardReset(page: Page) {
  await page.getByText("release: 1.4.0").first().click({ button: "right" });
  await page.getByRole("menuitem", { name: "Reset here, discard everything" }).click();
}

test("a risky reset shows what is at stake and saves a recovery point", async ({ page }) => {
  await open(page, "History");
  await hardReset(page);
  const dialog = page.getByRole("alertdialog");
  await expect(dialog).toContainText("Commits that would be on no branch");
  await expect(dialog).toContainText("feat: card payments via Stripe");
  await expect(dialog).toContainText("src/server.ts");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).toBeHidden();

  await hardReset(page);
  await page.getByRole("alertdialog").getByRole("button", { name: "Continue" }).click();
  await page.getByRole("button", { name: "Recovery points", exact: true }).click();
  await expect(page.getByText("Before reset")).toBeVisible();
  await page.getByRole("button", { name: "Restore" }).first().click();
  await page.getByRole("alertdialog").getByRole("button", { name: "Restore" }).click();
  await expect(page.getByText("State restored")).toBeVisible();
});

test("Git Doctor shows the command before fixing", async ({ page }) => {
  await open(page, "Git Doctor");
  await expect(page.getByText("Left-over lock file")).toBeVisible();
  await expect(page.getByText("git config --local --unset-all core.hooksPath")).toBeVisible();
  const lock = page.locator("section", { hasText: "Left-over lock file" });
  await lock.getByRole("button", { name: "Fix" }).click();
  await expect(page.getByText("Left-over lock file")).toBeHidden();
});

test("bisect narrows down to one commit, by hand and by command", async ({ page }) => {
  await open(page, "Find the breaking commit");
  await page.getByRole("button", { name: "Start searching" }).click();
  await expect(page.getByText("Now testing")).toBeVisible();
  await page.getByRole("button", { name: "It works" }).click();
  await page.getByRole("textbox", { name: "Test command" }).fill("npm test");
  await page.getByRole("button", { name: "Search automatically" }).click();
  await expect(page.getByText("The problem first appears in this commit")).toBeVisible();
  await page.getByRole("button", { name: "Finish and go back" }).click();
  await expect(page.getByRole("button", { name: "Start searching" })).toBeVisible();
});

test("a task workspace can be followed, tested and taken from", async ({ page }) => {
  await open(page, "Agent workspaces");
  await page.getByRole("textbox", { name: "Task name" }).fill("Faster export");
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await expect(page.getByText("task/faster-export")).toBeVisible();

  const task = page.getByRole("region", { name: "Add order search" });
  await task.getByRole("button", { name: "src/routes/orders.ts" }).click();
  await expect(task.getByText("search is case-insensitive")).toBeVisible();
  await expect(task.getByRole("button", { name: "Take hunk 2" })).toBeVisible();
  await task.getByRole("checkbox", { name: "src/search/index.ts" }).check();
  await task.getByRole("button", { name: "Take selected (1)" }).click();
  await expect(page.getByText("Changes copied into the main checkout")).toBeVisible();
  await page.getByRole("textbox", { name: "Test command" }).fill("npm test");
  await task.getByRole("button", { name: "Run tests" }).click();
  await expect(task.getByText("Tests passed", { exact: true })).toBeVisible();
});

test("the diff marks changed words and highlights code", async ({ page }) => {
  await open(page, "History");
  await page.getByText("feat: card payments via Stripe").first().click();
  const diff = page.locator(".diff-block");
  await expect(diff.locator(".kw").first()).toHaveText("const");
  await expect(diff.locator(".mark").first()).toBeVisible();
  await page.getByRole("button", { name: "Ignore whitespace" }).click();
  await expect(page.locator(".diff-block")).toContainText("search is case-insensitive");
});

test("word, move, JSON and CSV comparisons", async ({ page }) => {
  await open(page);
  // The comparison helpers run in the page, exactly as the application loads them.
  const result = await page.evaluate(async () => {
    const load = (path: string) => import(/* @vite-ignore */ path);
    const words = await load("/src/lib/diff/words.ts");
    const moved = await load("/src/lib/diff/moved.ts");
    const data = await load("/src/lib/diff/structured.ts");
    const block = ["const total = items.reduce((sum, item) => sum + item.price, 0);", "if (total > limit) throw new Error('over the limit');", "return { total, currency: order.currency };"];
    return {
      words: words.wordDiff("const a = toCents(order.total);", "const a = toCents(order.sum);"),
      unrelated: words.wordDiff("import fs from 'node:fs';", "}"),
      moved: [...moved.movedLines([...block.map((l) => `-${l}`), " keep", ...block.map((l) => `+  ${l}`)])],
      json: data.jsonChanges('{"a":1,"list":[1,2]}', '{"list":[1,3],"a":1,"b":true}'),
      csv: data.csvRows(data.parseCsv('a,b\n1,"x,y"\n2,z\n'), data.parseCsv('a,b\n1,"x,y"\n2,q\n3,n\n')).map((r: { kind: string }) => r.kind),
    };
  });
  expect(result.words.before).toEqual([[24, 29]]);
  expect(result.unrelated).toBeNull();
  expect(result.moved.sort((a: number, b: number) => a - b)).toEqual([0, 1, 2, 4, 5, 6]);
  expect(result.json).toEqual([
    { path: "list[1]", before: "2", after: "3" },
    { path: "b", after: "true" },
  ]);
  expect(result.csv).toEqual(["same", "same", "changed", "added"]);
});

test("a very long diff renders only the lines in view", async ({ page }) => {
  await open(page, "History");
  await page.evaluate(async () => {
    const path = "/src/lib/mock.ts";
    const { mock } = await import(/* @vite-ignore */ path);
    const lines = Array.from({ length: 40_000 }, (_, i) => `+const value${i} = ${i};`);
    mock.commitDiff = async () => ({ truncated: false, binary: false, text: ["@@ -0,0 +1,40000 @@", ...lines].join("\n") });
  });
  await page.getByText("feat: card payments via Stripe").first().click();
  const view = page.locator(".diff-virtual");
  await expect(view).toContainText("value0");
  expect(await view.locator(".vr-row").count()).toBeLessThan(200);
  await view.evaluate((el) => (el.scrollTop = el.scrollHeight));
  await expect(view).toContainText("value39999");
});
