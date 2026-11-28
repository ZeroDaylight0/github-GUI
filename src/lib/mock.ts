/**
 * Demo backend used when the UI runs in a plain browser (`npm run dev` without Tauri).
 * It lets the interface be developed, tested and screenshotted without a real repository.
 */
import type {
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
      ahead: 1,
      behind: 0,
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
  repoStashes: async (): Promise<Stash[]> => [
    { name: "stash@{0}", message: "On feature/payments: WIP payment tests", time: now - 5_400 },
  ],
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
