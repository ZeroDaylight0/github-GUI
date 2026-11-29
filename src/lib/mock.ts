/**
 * Demo backend used when the UI runs in a plain browser (`npm run dev` without Tauri).
 * It lets the interface be developed, tested and screenshotted without a real repository.
 */
import type {
  BlameLine,
  ConsoleResult,
  FileCommit,
  Hook,
  LfsInfo,
  LfsLock,
  Person,
  StarterFiles,
  StarterResult,
  NetConfig,
  OperationState,
  PullDetail,
  RebaseCommit,
  RebaseStep,
  ReflogEntry,
  Signing,
  SshKey,
  Submodule,
  Worktree,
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
  RunJob,
  FileList,
  CloneOptions,
  ScaleInfo,
  JenkinsConfig,
  ScaleSettings,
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

import { aiMock, toolMock } from "./mock-ai";
import { stageMock } from "./mock-stage";

export const DEMO_PATH = "C:\\Projects\\shop-api";

let jenkins: JenkinsConfig | null = null;
let scale: ScaleInfo = {
  trackedFiles: 1_284,
  partial: null,
  shallow: false,
  sparse: false,
  sparseFolders: [],
  fsmonitor: false,
  fsmonitorSupported: true,
  untrackedCache: false,
  manyFiles: false,
  commitGraph: true,
  maintenance: false,
  large: false,
};

let changes: FileChange[] = [
  { path: "src/server.ts", origPath: null, kind: "modified", staged: false, unstaged: true, size: 4_210 },
  { path: "src/routes/orders.ts", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 9_874 },
  { path: "src/routes/users.ts", origPath: null, kind: "modified", staged: false, unstaged: true, size: 3_112 },
  { path: "legacy/auth.js", origPath: null, kind: "deleted", staged: false, unstaged: true, size: null },
  { path: "README.md", origPath: null, kind: "modified", staged: false, unstaged: true, size: 2_048 },
  { path: "assets/demo.mp4", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 148_897_792 },
  { path: ".env", origPath: null, kind: "untracked", staged: false, unstaged: true, size: 96 },
];

/**
 * Stress mode for tests and benchmarks: `localStorage["grafit.demo.large"] = "300000"` makes
 * the demo project a monorepo with that many files and a long history.
 */
const largeCount = (() => {
  try {
    return Number(localStorage.getItem("grafit.demo.large")) || 0;
  } catch {
    return 0;
  }
})();
let largeFiles: string[] | null = null;
/** `localStorage["grafit.demo.filesUrl"]`: a real repository's `git ls-files` output instead. */
const largeFilesUrl = (() => {
  try {
    return localStorage.getItem("grafit.demo.filesUrl");
  } catch {
    return null;
  }
})();
async function largeList(): Promise<string[]> {
  if (largeFiles) return largeFiles;
  if (largeFilesUrl) {
    const text = await (await fetch(largeFilesUrl)).text();
    largeFiles = text.split("\n").filter(Boolean);
  } else {
    largeFiles = bigTree(largeCount);
  }
  return largeFiles;
}
function bigTree(n: number): string[] {
  const out: string[] = [];
  const exts = ["ts", "rs", "md", "json", "cc", "h", "py"];
  for (let i = 0; out.length < n; i++) {
    const pkg = `packages/pkg-${String(i % 400).padStart(3, "0")}`;
    const mod = `module-${(i >> 4) % 64}`;
    out.push(`${pkg}/src/${mod}/file-${i}.${exts[i % exts.length]}`);
  }
  return out.sort();
}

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
let signing: Signing = { enabled: false, format: "ssh", key: "" };
let hooks: Hook[] = [
  { name: "pre-commit", enabled: true },
  { name: "commit-msg", enabled: false },
];
let lfsPatterns = ["*.mp4", "*.psd"];
let lfsLocks: LfsLock[] = [{ id: "7", path: "design/hero.psd", owner: "dev-b", lockedAt: "2026-11-27T16:20:00Z" }];
let sshKeys: SshKey[] = [
  { name: "id_ed25519.pub", path: "C:\\Users\\dev\\.ssh\\id_ed25519.pub", kind: "ssh-ed25519", comment: "dev@laptop", public: "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDemoKeyOnly dev@laptop" },
];
let conflictState: OperationState = { kind: null, conflicts: [] };
const conflictText = [
  "export function total(cart: Cart) {",
  "<<<<<<< HEAD",
  "  return cart.items.reduce((s, i) => s + i.price * i.qty, 0);",
  "||||||| base",
  "  return cart.items.reduce((s, i) => s + i.price, 0);",
  "=======",
  "  const sum = cart.items.reduce((s, i) => s + i.price * i.qty, 0);",
  "  return sum - (cart.discount ?? 0);",
  ">>>>>>> hotfix/cart-total",
  "}",
  "",
].join("\n");
let behind = 2;

export const mock = {
  ...aiMock,
  ...toolMock,
  ...stageMock,
  gitInfo: async (): Promise<GitBinary | null> =>
    localStorage.getItem("grafit.demo.noGit") ? null : { path: "C:\\Program Files\\Git\\cmd\\git.exe", version: "2.47.1", source: "system" },
  mingitInstall: async (): Promise<GitBinary> => {
    await wait(800);
    localStorage.removeItem("grafit.demo.noGit");
    return { path: "C:\\Users\\dev\\AppData\\Local\\Grafit\\git\\cmd\\git.exe", version: "2.47.1.windows.1", source: "bundled" };
  },
  repoOpen: async (path: string): Promise<RepoInfo> => ({
    path,
    name: path.split(/[\\/]/).pop() ?? path,
    isRepo: true,
    parentRepo: null,
    remotes: [{ name: "origin", url: "https://github.com/acme/shop-api.git" }],
  }),
  repoInit: async (path: string): Promise<RepoInfo> => mock.repoOpen(path),
  repoClone: async (url: string, parent: string, options?: CloneOptions): Promise<RepoInfo> => {
    // Lets the end-to-end tests see exactly what the UI asked for.
    (globalThis as { __lastClone?: unknown }).__lastClone = { url, options };
    return mock.repoOpen(`${parent}\\${url.split("/").pop()?.replace(/\.git$/, "") ?? "repo"}`);
  },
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
  repoFiles: async (_p?: string, known?: string): Promise<FileList> => {
    if (largeCount) {
      const list = await largeList();
      return { stamp: `large-${largeCount}`, files: known === `large-${largeCount}` ? null : list };
    }
    const files = [...new Set([...tracked, ...changes.filter((c) => c.kind !== "deleted").map((c) => c.path)])].sort();
    const stamp = files.join("|").length.toString(36) + files.length;
    return { stamp, files: known === stamp ? null : files };
  },
  scaleInfo: async (): Promise<ScaleInfo> => {
    if (largeCount && scale.trackedFiles !== largeCount) {
      scale = { ...scale, trackedFiles: largeCount, large: largeCount >= 50_000, commitGraph: false, partial: "blob:none" };
    }
    return { ...scale };
  },
  scaleApply: async (_p: string, s: ScaleSettings): Promise<ScaleInfo> => {
    await wait(400);
    scale = { ...scale, ...s };
    return { ...scale };
  },
  sparseSet: async (_p: string, folders: string[]): Promise<ScaleInfo> => {
    await wait(300);
    scale = { ...scale, sparse: folders.length > 0, sparseFolders: folders };
    return { ...scale };
  },
  repoFolders: async (_p: string, parent?: string): Promise<string[]> => {
    if (parent) return [];
    if (largeCount) return [...new Set((await largeList()).map((f) => f.split("/")[0]))].slice(0, 200);
    return ["docs", "scripts", "src", "tests"];
  },
  jenkinsConfig: async (): Promise<JenkinsConfig | null> => jenkins,
  jenkinsConfigure: async (_p: string, url: string, user: string, token?: string): Promise<JenkinsConfig | null> => {
    await wait(300);
    if (!url.trim()) return (jenkins = null);
    if (!/^https?:\/\//.test(url.trim())) throw new Error("Paste the job's address, for example https://ci.example.com/job/shop-api");
    jenkins = { url: url.trim().replace(/\/+$/, ""), user, hasToken: !!token || !!jenkins?.hasToken };
    return jenkins;
  },
  repoUnshallow: async (): Promise<ScaleInfo> => {
    await wait(600);
    scale = { ...scale, shallow: false };
    return { ...scale };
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
    { id: 2, at: Date.now() - 3000, dir: DEMO_PATH, command: "git ls-files -z --cached", millis: 9, ok: true, error: null },
    { id: 3, at: Date.now() - 2000, dir: DEMO_PATH, command: "git log --all --topo-order -n400 --format=…", millis: 38, ok: true, error: null },
    { id: 4, at: Date.now() - 1000, dir: DEMO_PATH, command: "git for-each-ref refs/heads refs/remotes", millis: 6, ok: true, error: null },
  ],
  repoLog: async (_p: string, limit = 400, skip = 0): Promise<Commit[]> => {
    if (!largeCount) return history.slice(skip, skip + limit);
    // A long linear history after the demo commits, generated page by page.
    const out: Commit[] = [];
    for (let i = skip; i < skip + limit && i < largeCount; i++) {
      if (i < history.length) out.push(history[i]);
      else {
        const oid = (0x10000000 + i).toString(16);
        const parent = (0x10000000 + i + 1).toString(16);
        out.push(c(oid, i + 1 < largeCount ? [parent] : [], `dev-${"abc"[i % 3]}`, 259_200 + i * 600, `chore: generated commit ${i}`));
      }
    }
    if (skip < history.length && out.length > history.length - skip) {
      // Link the last demo commit to the generated chain.
      const last = out[history.length - 1 - skip];
      if (last) out[history.length - 1 - skip] = { ...last, parents: [(0x10000000 + history.length).toString(16)] };
    }
    return out;
  },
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

  repoFetch: async (path?: string): Promise<SyncResult> => {
    await wait(600);
    if (path?.includes("offline")) throw new Error("Could not resolve host: git.example.com");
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
    features: { issues: true, ci: true, releases: true, sshKeys: true },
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
  hostingRunJobs: async (_p: string, run: number): Promise<RunJob[]> => {
    await wait(200);
    const failed = run === 1;
    return [
      { id: run * 10 + 1, name: "build (ubuntu-latest)", status: "completed", conclusion: "success" },
      { id: run * 10 + 2, name: "test (ubuntu-latest)", status: run === 3 ? "in_progress" : "completed", conclusion: run === 3 ? null : failed ? "failure" : "success" },
    ];
  },
  hostingJobLog: async (_p: string, _run: number, job: number): Promise<string> => {
    await wait(200);
    const failed = job === 12;
    return [
      "2026-11-28T10:00:01Z ##[group]Run actions/checkout@v5",
      "2026-11-28T10:00:02Z Syncing repository: acme/shop-api",
      "2026-11-28T10:00:03Z ##[endgroup]",
      "2026-11-28T10:00:04Z > npm ci",
      "2026-11-28T10:00:19Z added 412 packages in 15s",
      "2026-11-28T10:00:20Z > npm test",
      failed ? "2026-11-28T10:00:31Z FAIL src/routes/orders.test.ts" : "2026-11-28T10:00:31Z PASS src/routes/orders.test.ts",
      failed ? "2026-11-28T10:00:31Z   ✕ applies the discount to the cart total (12 ms)" : "2026-11-28T10:00:31Z   ✓ applies the discount to the cart total (12 ms)",
      failed ? "2026-11-28T10:00:32Z ##[error]Process completed with exit code 1." : "2026-11-28T10:00:32Z Tests: 48 passed, 48 total",
    ].join("\n");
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
  hostingPullDetail: async (_p: string, number: number): Promise<PullDetail> => {
    await wait(300);
    return {
      number,
      title: number === 48 ? "Card payments via Stripe" : "Rate limit the login endpoint",
      body: "Adds Stripe payment intents for card payments.\n\n- New `/payments` route\n- Webhook handler\n- Tests for refunds",
      author: "dev-a",
      state: "open",
      draft: false,
      head: "feature/payments",
      base: "main",
      url: `https://github.com/acme/shop-api/pull/${number}`,
      mergeable: true,
      files: [
        { path: "src/payments/stripe.ts", status: "added", additions: 6, deletions: 0, patch: "@@ -0,0 +1,6 @@\n+import Stripe from \"stripe\";\n+\n+export const stripe = new Stripe(process.env.STRIPE_KEY!);\n+\n+export const createIntent = (amount: number, currency: string) =>\n+  stripe.paymentIntents.create({ amount, currency });" },
        { path: "src/server.ts", status: "modified", additions: 2, deletions: 1, patch: "@@ -12,7 +12,8 @@\n const app = express();\n-app.use(express.json());\n+app.use(express.json({ limit: \"1mb\" }));\n+app.use(\"/payments\", payments);" },
      ],
    };
  },
  hostingReview: async () => {
    await wait(400);
  },
  hostingLineComment: async () => {
    await wait(400);
  },
  hostingMerge: async () => {
    await wait(600);
  },
  hostingAddSshKey: async () => {
    await wait(500);
  },

  fileDiff: async (_p: string, file: string, staged: boolean): Promise<string> =>
    staged
      ? ""
      : [
          `diff --git a/${file} b/${file}`,
          `--- a/${file}`,
          `+++ b/${file}`,
          "@@ -3,6 +3,7 @@ import { logger } from \"./lib/logger\";",
          " ",
          " const app = express();",
          "-app.use(express.json());",
          "+app.use(express.json({ limit: \"1mb\" }));",
          "+app.use(requestId());",
          " ",
          "@@ -20,4 +21,5 @@ app.listen(port, () => {",
          "   logger.info(`listening on ${port}`);",
          "+  logger.info(\"payments enabled\");",
          " });",
        ].join("\n"),
  patchApply: async () => {},
  operationState: async (): Promise<OperationState> => conflictState,
  operationContinue: async () => {
    conflictState = { kind: null, conflicts: [] };
  },
  conflictRead: async (): Promise<string> => conflictText,
  conflictResolve: async (_p: string, file: string) => {
    conflictState = { ...conflictState, conflicts: conflictState.conflicts.filter((f) => f !== file) };
  },
  conflictTake: async (_p: string, file: string) => {
    conflictState = { ...conflictState, conflicts: conflictState.conflicts.filter((f) => f !== file) };
  },
  branchMerge: async (_p: string, name: string) => {
    await wait(400);
    if (name.startsWith("hotfix")) {
      conflictState = { kind: "merge", conflicts: ["src/cart/total.ts"] };
      throw "CONFLICT (content): Merge conflict in src/cart/total.ts\nAutomatic merge failed; fix conflicts and then commit the result.";
    }
  },
  branchRebase: async () => {
    await wait(400);
  },
  rebaseCommits: async (): Promise<RebaseCommit[]> => [
    { oid: "5aa21f8c00000000000000000000000000000000", subject: "chore: update dependencies", author: "dev-a" },
    { oid: "1f0ce55b00000000000000000000000000000000", subject: "feat: payment webhooks", author: "dev-a" },
    { oid: "72c3a90e00000000000000000000000000000000", subject: "feat: payment model and migrations", author: "dev-b" },
    { oid: "a41f9c2e00000000000000000000000000000000", subject: "feat: card payments via Stripe", author: "dev-a" },
  ],
  rebaseRun: async (_p: string, _b: string, _steps: RebaseStep[]) => {
    await wait(700);
  },
  repoReflog: async (): Promise<ReflogEntry[]> => [
    { oid: "a41f9c2e", selector: "HEAD@{0}", action: "commit: feat: card payments via Stripe", time: now - 600 },
    { oid: "72c3a90e", selector: "HEAD@{1}", action: "commit: feat: payment model and migrations", time: now - 7_200 },
    { oid: "9be0d17a", selector: "HEAD@{2}", action: "checkout: moving from main to feature/payments", time: now - 9_000 },
    { oid: "3c1d2e4f", selector: "HEAD@{3}", action: "reset: moving to HEAD~1", time: now - 9_600 },
    { oid: "9be0d17a", selector: "HEAD@{4}", action: "commit: release: 1.4.0", time: now - 10_800 },
  ],
  fileHistory: async (_p: string, file: string): Promise<FileCommit[]> => [
    { oid: "a41f9c2e", subject: "feat: card payments via Stripe", author: "dev-a", time: now - 600, path: file },
    { oid: "1f0ce55b", subject: "feat: payment webhooks", author: "dev-a", time: now - 86_400, path: file },
    { oid: "0c9d8e7f", subject: "init: API skeleton", author: "dev-a", time: now - 259_200, path: file.replace("server", "index") },
  ],
  fileBlame: async (): Promise<BlameLine[]> =>
    [
      ["0c9d8e7f", "dev-a", 259_200, "init: API skeleton", 'import express from "express";'],
      ["0c9d8e7f", "dev-a", 259_200, "init: API skeleton", 'import { logger } from "./lib/logger";'],
      ["0c9d8e7f", "dev-a", 259_200, "init: API skeleton", ""],
      ["0c9d8e7f", "dev-a", 259_200, "init: API skeleton", "const app = express();"],
      ["1f0ce55b", "dev-a", 86_400, "feat: payment webhooks", "app.use(express.json());"],
      ["1f0ce55b", "dev-a", 86_400, "feat: payment webhooks", 'app.use("/webhooks", webhooks);'],
      ["a41f9c2e", "dev-a", 600, "feat: card payments via Stripe", 'app.use("/payments", payments);'],
      ["0c9d8e7f", "dev-a", 259_200, "init: API skeleton", 'app.get("/health", health);'],
    ].map(([oid, author, ago, summary, text], i) => ({
      oid: oid as string,
      author: author as string,
      time: now - (ago as number),
      summary: summary as string,
      line: i + 1,
      text: text as string,
    })),
  repoWorktrees: async (): Promise<Worktree[]> => [
    { path: DEMO_PATH, branch: "feature/payments", head: "a41f9c2", main: true, locked: false },
    { path: "C:\\Projects\\shop-api-hotfix", branch: "hotfix/cart-total", head: "e88a012", main: false, locked: false },
  ],
  worktreeAdd: async () => {},
  worktreeRemove: async () => {},
  repoSubmodules: async (): Promise<Submodule[]> => [
    { path: "vendor/payments-sdk", oid: "4e5f6a7", state: "ok", describe: "v2.3.1" },
    { path: "docs/theme", oid: "8b9c0d1", state: "uninitialized", describe: null },
  ],
  submodulesUpdate: async (): Promise<string> => (await wait(500), "Submodule path 'docs/theme': checked out '8b9c0d1'"),
  lfsInfo: async (): Promise<LfsInfo> => ({ installed: true, version: "git-lfs/3.6.0", patterns: lfsPatterns }),
  lfsTrack: async (_p: string, pattern: string, untrack: boolean) => {
    lfsPatterns = untrack ? lfsPatterns.filter((x) => x !== pattern) : [...lfsPatterns, pattern];
  },
  lfsPull: async (): Promise<string> => "Downloading LFS objects: 100% (3/3), 148 MB",
  lfsLocks: async (): Promise<LfsLock[]> => lfsLocks,
  lfsLock: async (_p: string, file: string, unlock: boolean) => {
    await wait(250);
    lfsLocks = unlock
      ? lfsLocks.filter((l) => l.path !== file)
      : [...lfsLocks, { id: String(lfsLocks.length + 10), path: file, owner: "dev-a", lockedAt: new Date().toISOString() }];
  },
  repoPeople: async (): Promise<Person[]> => [
    { name: "dev-a", email: "dev-a@example.com", commits: 41 },
    { name: "dev-b", email: "dev-b@example.com", commits: 23 },
    { name: "ci-bot", email: "ci-bot@acme.dev", commits: 6 },
  ],
  commitTemplate: async (): Promise<string | null> => null,
  repoStarterFiles: async (_p: string, f: StarterFiles): Promise<StarterResult> => {
    await wait(200);
    const written = [f.readme && "README.md", f.gitignore && ".gitignore", f.license && "LICENSE"].filter(Boolean) as string[];
    return { written, skipped: [] };
  },
  signingGet: async (): Promise<Signing> => signing,
  signingSet: async (_p: string, s: Signing) => {
    signing = s;
  },
  repoHooks: async (): Promise<Hook[]> => hooks,
  hookToggle: async (_p: string, name: string, enable: boolean) => {
    hooks = hooks.map((h) => (h.name === name ? { ...h, enabled: enable } : h));
  },
  patchCreate: async (): Promise<string[]> => ["C:\\Patches\\0001-feat-card-payments-via-Stripe.patch"],
  patchApplyFile: async (): Promise<string> => "Applying: feat: card payments via Stripe",
  gitConsole: async (_p: string, line: string): Promise<ConsoleResult> => {
    const cmd = line.replace(/^git\s+/, "").trim();
    if (cmd.startsWith("status")) return { ok: true, output: "On branch feature/payments\nYour branch is ahead of 'origin/feature/payments' by 1 commit.\n\nChanges not staged for commit:\n\tmodified:   src/server.ts\n\tmodified:   src/routes/users.ts\n" };
    if (cmd.startsWith("log")) return { ok: true, output: history.map((c) => `${c.oid.slice(0, 7)} ${c.subject}`).join("\n") };
    if (cmd.startsWith("branch")) return { ok: true, output: branches.filter((b) => !b.remote).map((b) => `${b.current ? "*" : " "} ${b.name}`).join("\n") };
    return { ok: false, output: `This is the web demo: try "git status", "git log" or "git branch".` };
  },

  adminPolicy: async (): Promise<Record<string, unknown> | null> => null,
  saveText: async () => {},
  revealFolder: async () => {},
  openInEditor: async () => {},
  installedEditors: async (): Promise<string[]> => ["code", "idea"],
  openTerminal: async () => {},
  sshKeys: async (): Promise<SshKey[]> => sshKeys,
  sshGenerate: async (comment: string, _pass?: string, securityKey = false): Promise<SshKey> => {
    const kind = securityKey ? "sk-ssh-ed25519@openssh.com" : "ssh-ed25519";
    const name = securityKey ? "id_ed25519_sk_grafit.pub" : "id_ed25519_grafit.pub";
    const k: SshKey = { name, path: `C:\\Users\\dev\\.ssh\\${name}`, kind, comment, public: `${kind} AAAAC3NzaC1lZDI1NTE5AAAAIGrafitDemo ${comment}` };
    sshKeys = [...sshKeys, k];
    return k;
  },
  netConfigure: async (_c: NetConfig) => {},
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
