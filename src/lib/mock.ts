/**
 * Demo backend used when the UI runs in a plain browser (`npm run dev` without Tauri).
 * It lets the interface be developed, tested and screenshotted without a real repository.
 */
import type {
  Account,
  DeviceCode,
  DevicePoll,
  HostedRepo,
  Issue,
  NewPull,
  NewRepo,
  PullMode,
  PullRequest,
  Release,
  RemoteRepoSummary,
  ResetMode,
  StashAction,
  SyncResult,
  Tag,
  WorkflowRun,
  CommandEntry,
  Stash,
  Branch,
  Commit,
  CommitFile,
  CommitPlan,
  CommitResult,
  Diff,
  FileChange,
  GitBinary,
  RepoInfo,
  Status,
} from "./api";

export const DEMO_PATH = "C:\\Projects\\shop-api";

let changes: FileChange[] = [
  { path: "src/server.ts", origPath: null, kind: "modified", staged: false, unstaged: true, size: 4_210 },
  { path: "src/routes/orders.ts", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 9_874 },
  { path: "src/routes/users.ts", origPath: null, kind: "modified", staged: false, unstaged: true, size: 3_112 },
  { path: "legacy/auth.js", origPath: null, kind: "deleted", staged: false, unstaged: true, size: null },
  { path: "README.md", origPath: null, kind: "modified", staged: false, unstaged: true, size: 2_048 },
  { path: "assets/demo.mp4", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 148_897_792 },
  { path: ".env", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 96 },
];

const tracked = [
  ".gitignore",
  "package.json",
  "tsconfig.json",
  "src/server.ts",
  "src/db/pool.ts",
  "src/db/migrations/001_init.sql",
  "src/routes/users.ts",
  "src/routes/health.ts",
  "src/lib/logger.ts",
  "tests/orders.test.ts",
  "tests/users.test.ts",
  "README.md",
  "docs/api.md",
];

let head = 42;

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const iso = (agoSeconds: number) => new Date(Date.now() - agoSeconds * 1000).toISOString();
const unix = () => Math.floor(Date.now() / 1000);

let accounts: Account[] = [
  { id: "demo-1", provider: "github", host: "github.com", login: "acme-dev", name: "Acme Developer", isDefault: true },
];
let stashes: Stash[] | null = null;
let tags: Tag[] = [{ name: "v1.4.0", oid: "9be0d17", message: "Release 1.4.0", time: unix() - 10_800 }];
let devicePolls = 0;
let ahead = 1;
let behind = 2;

export const mock = {
  gitInfo: async (): Promise<GitBinary> => ({ path: "C:\\Program Files\\Git\\cmd\\git.exe", version: "2.47.1", source: "system" }),
  repoOpen: async (path: string): Promise<RepoInfo> => ({
    path,
    name: path.split(/[\\/]/).pop() ?? path,
    isRepo: true,
    parentRepo: null,
    remotes: [{ name: "origin", url: "https://github.com/acme/shop-api.git" }],
  }),
  repoInit: async (path: string): Promise<RepoInfo> => mock.repoOpen(path),
  repoClone: async (url: string, parent: string): Promise<RepoInfo> =>
    mock.repoOpen(`${parent}\\${url.split("/").pop()?.replace(/\.git$/, "") ?? "repo"}`),
  repoStatus: async (): Promise<Status> => ({
    branch: {
      head: branches.find((b) => b.current)?.name ?? "main",
      oid: "a41f9c2",
      upstream: "origin/feature/payments",
      ahead,
      behind,
      detached: false,
      unborn: false,
    },
    files: changes,
  }),
  repoFiles: async (): Promise<string[]> => {
    const all = new Set([...tracked, ...changes.filter((c) => c.kind !== "deleted").map((c) => c.path)]);
    return [...all].sort();
  },
  repoCommit: async (_path: string, plans: CommitPlan[]): Promise<CommitResult[]> => {
    const done = new Set(plans.flatMap((p) => p.files));
    changes = changes.filter((c) => !done.has(c.path));
    return plans.map((p) => ({ oid: (head++).toString(16).padStart(7, "0"), message: p.message, files: p.files.length }));
  },
  repoStashes: async (): Promise<Stash[]> =>
    (stashes ??= [{ name: "stash@{0}", message: "On feature/payments: WIP payment tests", time: now - 5_400 }]),
  gitCommandLog: async (): Promise<CommandEntry[]> => [
    { id: 1, at: Date.now() - 4000, dir: DEMO_PATH, command: "git status --porcelain=v2 --branch -z --untracked-files=all", millis: 21, ok: true, error: null },
    { id: 2, at: Date.now() - 3000, dir: DEMO_PATH, command: "git ls-files -z --cached --others --exclude-standard", millis: 9, ok: true, error: null },
    { id: 3, at: Date.now() - 2000, dir: DEMO_PATH, command: "git log --all --topo-order -n400 --format=…", millis: 38, ok: true, error: null },
    { id: 4, at: Date.now() - 1000, dir: DEMO_PATH, command: "git for-each-ref refs/heads refs/remotes", millis: 6, ok: true, error: null },
  ],
  repoLog: async (): Promise<Commit[]> => history,
  repoBranches: async (): Promise<Branch[]> => branches,
  branchCheckout: async (_p: string, name: string) => {
    branches = branches.map((b) => ({ ...b, current: !b.remote && b.name === name }));
  },
  branchCreate: async (_p: string, name: string, checkout: boolean) => {
    if (checkout) branches = branches.map((b) => ({ ...b, current: false }));
    branches = [...branches, { name, remote: false, current: checkout, upstream: null, oid: "a41f9c2" }];
  },
  branchDelete: async (_p: string, name: string) => {
    branches = branches.filter((b) => b.remote || b.name !== name);
  },
  commitFiles: async (): Promise<CommitFile[]> => [
    { path: "src/payments/stripe.ts", status: "A", additions: 64, deletions: 0 },
    { path: "src/server.ts", status: "M", additions: 18, deletions: 9 },
    { path: "package.json", status: "M", additions: 4, deletions: 3 },
  ],
  commitDiff: async (): Promise<Diff> => ({
    truncated: false,
    binary: false,
    text: [
      "diff --git a/src/server.ts b/src/server.ts",
      "--- a/src/server.ts",
      "+++ b/src/server.ts",
      "@@ -12,7 +12,14 @@ export async function createPayment(order: Order) {",
      "   const amount = toCents(order.total);",
      "-  const intent = await legacyCharge(amount);",
      "+  const intent = await stripe.paymentIntents.create({",
      "+    amount,",
      "+    currency: order.currency,",
      "+    metadata: { orderId: order.id },",
      "+  });",
      "   await saveIntent(order.id, intent.id);",
      "   return intent.client_secret;",
      "",
    ].join("\n"),
  }),
  accountsList: async (): Promise<Account[]> => accounts,
  accountAdd: async (provider: Account["provider"], host: string, token: string): Promise<Account> => {
    await wait(500);
    if (token.trim().length < 8) throw "The token was rejected. Check that it is correct and not expired.";
    const a: Account = { id: `demo-${accounts.length + 1}`, provider, host, login: `${provider}-user`, name: null, isDefault: accounts.length === 0 };
    accounts = [...accounts, a];
    return a;
  },
  accountRemove: async (id: string) => {
    const wasDefault = accounts.find((a) => a.id === id)?.isDefault;
    accounts = accounts.filter((a) => a.id !== id);
    if (wasDefault && accounts[0]) accounts[0] = { ...accounts[0], isDefault: true };
  },
  accountSetDefault: async (id: string) => {
    accounts = accounts.map((a) => ({ ...a, isDefault: a.id === id }));
  },
  githubClientId: async (): Promise<string | null> => "demo-client-id",
  githubWebAvailable: async (): Promise<boolean> => true,
  githubWebSignin: async (): Promise<Account> => {
    await wait(2200);
    const account: Account = { id: `demo-${accounts.length + 1}`, provider: "github", host: "github.com", login: "acme-ops", name: "Acme Ops", isDefault: accounts.length === 0 };
    accounts = [...accounts, account];
    return account;
  },
  githubWebCancel: async () => {},
  githubDeviceStart: async (): Promise<DeviceCode> => {
    devicePolls = 0;
    return { deviceCode: "demo", userCode: "WDJB-MJHT", verificationUri: "https://github.com/login/device", interval: 1, expiresIn: 900 };
  },
  githubDevicePoll: async (host: string): Promise<DevicePoll> => {
    if (++devicePolls < 3) return { state: "pending", slowDown: false };
    const account: Account = { id: `demo-${accounts.length + 1}`, provider: "github", host, login: "acme-ops", name: "Acme Ops", isDefault: accounts.length === 0 };
    accounts = [...accounts, account];
    return { state: "done", account };
  },

  repoFetch: async (): Promise<SyncResult> => {
    await wait(600);
    return { output: "From github.com:acme/shop-api\n   9be0d17..c51e2aa  main -> origin/main" };
  },
  repoPull: async (_p: string, _mode: PullMode): Promise<SyncResult> => {
    await wait(700);
    behind = 0;
    return { output: "Fast-forward\n 2 files changed, 14 insertions(+), 3 deletions(-)" };
  },
  repoPush: async (): Promise<SyncResult> => {
    await wait(800);
    if (behind > 0)
      throw "The remote has commits you do not have yet. Pull first, then push again.\n\n! [rejected] feature/payments -> feature/payments (fetch first)";
    ahead = 0;
    return { output: "To github.com:acme/shop-api.git\n   72c3a90..a41f9c2  feature/payments -> feature/payments" };
  },
  tagPush: async (): Promise<SyncResult> => ({ output: "* [new tag] pushed" }),

  filesStage: async () => {},
  filesUnstage: async () => {},
  filesDiscard: async (_p: string, items: { path: string; untracked: boolean }[]) => {
    const gone = new Set(items.map((i) => i.path));
    changes = changes.filter((c) => !gone.has(c.path));
  },
  worktreeDiff: async (_p: string, file: string, untracked: boolean): Promise<Diff> => ({
    truncated: false,
    binary: file.endsWith(".mp4"),
    text: untracked
      ? ["@@ -0,0 +1,6 @@", '+import { Router } from "express";', "+", "+export const orders = Router();", "+", '+orders.get("/", listOrders);', '+orders.post("/", createOrder);'].join("\n")
      : [
          '@@ -3,9 +3,11 @@ import { logger } from "./lib/logger";',
          " ",
          " const app = express();",
          "-app.use(express.json());",
          '+app.use(express.json({ limit: "1mb" }));',
          "+app.use(requestId());",
          " ",
          ' app.use("/users", users);',
          '+app.use("/orders", orders);',
          ' app.get("/health", health);',
        ].join("\n"),
  }),
  commitUndo: async () => {
    changes = [{ path: "src/payments/stripe.ts", origPath: null, kind: "added", staged: true, unstaged: false, size: 2_310 }, ...changes];
  },
  commitAmend: async () => {},
  commitRevert: async () => {},
  commitCherryPick: async () => {},
  repoReset: async (_p: string, _oid: string, _mode: ResetMode) => {},
  operationAbort: async () => {},
  repoTags: async (): Promise<Tag[]> => tags,
  tagCreate: async (_p: string, name: string, oid: string, message?: string) => {
    tags = [{ name, oid: oid.slice(0, 7), message: message ?? "", time: unix() }, ...tags];
  },
  tagDelete: async (_p: string, name: string) => {
    tags = tags.filter((t) => t.name !== name);
  },
  stashPush: async (_p: string, message: string | undefined) => {
    const list = await mock.repoStashes();
    stashes = [{ name: "", message: `On feature/payments: ${message || "WIP"}`, time: unix() }, ...list].map((s, i) => ({ ...s, name: `stash@{${i}}` }));
    changes = [];
  },
  stashAction: async (_p: string, name: string, action: StashAction) => {
    const list = await mock.repoStashes();
    if (action !== "apply") stashes = list.filter((s) => s.name !== name).map((s, i) => ({ ...s, name: `stash@{${i}}` }));
  },
  remoteAdd: async (path: string): Promise<RepoInfo> => mock.repoOpen(path),

  hostingRepo: async (): Promise<HostedRepo> => ({
    provider: "github",
    host: "github.com",
    owner: "acme",
    name: "shop-api",
    webUrl: "https://github.com/acme/shop-api",
    account: accounts[0]?.login ?? null,
  }),
  hostingPulls: async (_p: string, filter: string): Promise<PullRequest[]> => {
    await wait(300);
    const all: PullRequest[] = [
      { number: 48, title: "Card payments via Stripe", author: "dev-a", state: "open", draft: false, head: "feature/payments", base: "main", updatedAt: iso(600), url: "https://github.com/acme/shop-api/pull/48", labels: [{ name: "feature", color: "7c3aed" }] },
      { number: 47, title: "Rate limit the login endpoint", author: "dev-b", state: "open", draft: true, head: "fix/login-rate", base: "main", updatedAt: iso(5_400), url: "https://github.com/acme/shop-api/pull/47", labels: [{ name: "security", color: "dc2626" }] },
      { number: 41, title: "Cart total ignores discount", author: "dev-c", state: "merged", draft: false, head: "hotfix/cart-total", base: "main", updatedAt: iso(14_400), url: "https://github.com/acme/shop-api/pull/41", labels: [{ name: "bug", color: "d73a4a" }] },
    ];
    return filter === "all" ? all : all.filter((p) => (filter === "closed" ? p.state !== "open" : p.state === "open"));
  },
  hostingIssues: async (_p: string, filter: string): Promise<Issue[]> => {
    await wait(300);
    const all: Issue[] = [
      { number: 52, title: "Refunds are not shown in the order history", author: "dev-b", state: "open", comments: 4, updatedAt: iso(3_000), url: "https://github.com/acme/shop-api/issues/52", labels: [{ name: "bug", color: "d73a4a" }] },
      { number: 50, title: "Export orders to CSV", author: "dev-c", state: "open", comments: 1, updatedAt: iso(86_400), url: "https://github.com/acme/shop-api/issues/50", labels: [{ name: "enhancement", color: "a2eeef" }] },
      { number: 44, title: "Docs: describe the webhook retries", author: "dev-a", state: "closed", comments: 2, updatedAt: iso(259_200), url: "https://github.com/acme/shop-api/issues/44", labels: [{ name: "docs", color: "0075ca" }] },
    ];
    return filter === "all" ? all : all.filter((i) => i.state === (filter === "closed" ? "closed" : "open"));
  },
  hostingRuns: async (): Promise<WorkflowRun[]> => {
    await wait(300);
    return [
      { id: 3, name: "CI", title: "feat: card payments via Stripe", branch: "feature/payments", event: "push", status: "in_progress", conclusion: null, sha: "a41f9c2", createdAt: iso(120), url: "https://github.com/acme/shop-api/actions" },
      { id: 2, name: "CI", title: "release: 1.4.0", branch: "main", event: "push", status: "completed", conclusion: "success", sha: "9be0d17", createdAt: iso(10_800), url: "https://github.com/acme/shop-api/actions" },
      { id: 1, name: "Deploy", title: "Merge pull request #41", branch: "main", event: "push", status: "completed", conclusion: "failure", sha: "bb7d3e1", createdAt: iso(14_400), url: "https://github.com/acme/shop-api/actions" },
    ];
  },
  hostingReleases: async (): Promise<Release[]> => [
    { tag: "v1.4.0", name: "1.4.0", draft: false, prerelease: false, publishedAt: iso(10_800), url: "https://github.com/acme/shop-api/releases/tag/v1.4.0", assets: 3, downloads: 184 },
    { tag: "v1.3.2", name: "1.3.2", draft: false, prerelease: false, publishedAt: iso(864_000), url: "https://github.com/acme/shop-api/releases/tag/v1.3.2", assets: 3, downloads: 961 },
  ],
  hostingCreatePull: async (_p: string, _pull: NewPull): Promise<string> => {
    await wait(500);
    return "https://github.com/acme/shop-api/pull/49";
  },
  hostingUserRepos: async (): Promise<RemoteRepoSummary[]> => [
    { fullName: "acme/shop-api", description: "Orders and payments API", private: true, cloneUrl: "https://github.com/acme/shop-api.git", updatedAt: iso(600), stars: 12 },
    { fullName: "acme/storefront", description: "Web shop front end", private: false, cloneUrl: "https://github.com/acme/storefront.git", updatedAt: iso(7_200), stars: 87 },
    { fullName: "acme-dev/dotfiles", description: null, private: false, cloneUrl: "https://github.com/acme-dev/dotfiles.git", updatedAt: iso(604_800), stars: 3 },
  ],
  hostingPublish: async (_p: string, _a: string, repo: NewRepo): Promise<string> => {
    await wait(700);
    return `https://github.com/acme-dev/${repo.name}`;
  },
};

const now = Math.floor(Date.now() / 1000);
const c = (oid: string, parents: string[], author: string, ago: number, subject: string, refs: string[] = []): Commit => ({
  oid,
  parents,
  author,
  email: `${author.toLowerCase()}@example.com`,
  time: now - ago,
  subject,
  refs,
});

// A small, realistic topology: a feature branch on top of main, with one merged hotfix.
const history: Commit[] = [
  c("a41f9c2e", ["72c3a90e"], "dev-a", 600, "feat: card payments via Stripe", ["feature/payments", "origin/feature/payments"]),
  c("72c3a90e", ["9be0d17a"], "dev-b", 7_200, "feat: payment model and migrations"),
  c("9be0d17a", ["bb7d3e1a"], "dev-a", 10_800, "release: 1.4.0", ["main", "origin/main", "tag: v1.4.0"]),
  c("bb7d3e1a", ["1f0ce55b", "e88a012d"], "dev-c", 14_400, "Merge pull request #41 from hotfix/cart-total"),
  c("e88a012d", ["5aa21f8c"], "dev-c", 18_000, "fix: cart total ignores discount", ["hotfix/cart-total"]),
  c("1f0ce55b", ["5aa21f8c"], "dev-a", 86_400, "feat: payment webhooks"),
  c("5aa21f8c", ["0c9d8e7f"], "dev-a", 172_800, "chore: update dependencies"),
  c("0c9d8e7f", [], "dev-a", 259_200, "init: API skeleton"),
];

let branches: Branch[] = [
  { name: "feature/payments", remote: false, current: true, upstream: "origin/feature/payments", oid: "a41f9c2" },
  { name: "main", remote: false, current: false, upstream: "origin/main", oid: "9be0d17" },
  { name: "hotfix/cart-total", remote: false, current: false, upstream: null, oid: "e88a012" },
  { name: "origin/main", remote: true, current: false, upstream: null, oid: "9be0d17" },
  { name: "origin/feature/payments", remote: true, current: false, upstream: null, oid: "a41f9c2" },
];
