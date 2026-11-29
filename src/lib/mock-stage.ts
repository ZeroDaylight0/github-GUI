/** Demo data for safe operations, Git Doctor, bisect, task workspaces and comparisons. */
import type {
  BisectCommit,
  BisectMark,
  BisectState,
  BisectStep,
  BlobPair,
  Diff,
  DoctorFinding,
  DoctorReport,
  RecoveryPoint,
  SafetyOperation,
  SafetyPreview,
  ShellResult,
  Workspace,
} from "./api";

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));
const now = () => Math.floor(Date.now() / 1000);

let points: RecoveryPoint[] = [
  { id: "1795900000000", operation: "rebase", time: now() - 3_600, branch: "feature/payments", head: "a41f9c2e0b1d", files: 3, saved: [], branchOnly: false },
  { id: "1795800000000", operation: "deleteBranch", time: now() - 90_000, branch: "main", head: "9be0d17a5c22", files: 0, saved: [["spike/new-cache", "4f0d2a91"]], branchOnly: true },
];

function save(operation: string): string {
  const id = String(Date.now());
  points = [{ id, operation, time: now(), branch: "feature/payments", head: "a41f9c2e0b1d", files: 3, saved: [], branchOnly: operation === "deleteBranch" }, ...points];
  return id;
}

function preview(op: SafetyOperation): SafetyPreview {
  const p: SafetyPreview = { operation: op.kind, lost: [], incoming: [], rewritten: 0, changed: [], atRisk: [], conflicts: [], risky: false };
  if (op.kind === "reset") {
    p.lost = [
      { oid: "a41f9c2", subject: "feat: card payments via Stripe" },
      { oid: "72c3a90", subject: "feat: payment model and migrations" },
    ];
    if (op.mode === "hard") p.atRisk = ["src/server.ts", "src/routes/users.ts", "README.md"];
    p.risky = true;
  } else if (op.kind === "rebase") {
    p.rewritten = 2;
    p.risky = true;
  }
  return p;
}

const finding = (check: string, id: string, level: DoctorFinding["level"], subject: string, commands: string[] = []): DoctorFinding => ({
  key: `${id}:${subject}`,
  check,
  level,
  subject,
  commands,
});

let findings: DoctorFinding[] = [
  finding("largeFiles", "largeFile", "error", "assets/demo.mp4"),
  finding("state", "staleLock", "error", "index.lock", ["delete C:\\Projects\\shop-api\\.git\\index.lock"]),
  finding("hooks", "hooksPathMissing", "warn", ".githooks", ["git config --local --unset-all core.hooksPath"]),
  finding("config", "overridden", "info", "user.email: dev-a@example.com / dev-b@example.com", ["git config --local --unset-all user.email"]),
];

const subjects = [
  "feat: card payments via Stripe",
  "feat: payment model and migrations",
  "release: 1.4.0",
  "Merge pull request #41 from hotfix/cart-total",
  "fix: cart total ignores discount",
  "feat: payment webhooks",
  "refactor: order totals",
  "chore: update dependencies",
  "feat: order search",
  "init: API skeleton",
];
const ids = ["a41f9c2", "72c3a90", "9be0d17", "bb7d3e1", "e88a012", "1f0ce55", "3d7b6a4", "5aa21f8", "6c19e02", "0c9d8e7"];

/** The demo search is for a commit at this position (newest first). */
const CULPRIT = 4;
let range: { low: number; high: number; skipped: Set<number>; marks: Map<number, BisectMark>; current: number } | null = null;

function search(): BisectState {
  if (!range) return { active: false, commits: [], remaining: 0, steps: 0, culprits: [], ready: false };
  const { low, high, skipped, marks, current } = range;
  const commits: BisectCommit[] = ids.map((oid, i) => ({
    oid: `${oid}00`,
    short: oid,
    subject: subjects[i],
    author: i % 2 ? "dev-b" : "dev-a",
    time: now() - (i + 1) * 40_000,
    mark: marks.get(i) ?? null,
    suspect: i >= low && i < high,
    current: i === current,
  }));
  const untested = commits.filter((c, i) => c.suspect && i !== low && !skipped.has(i)).length;
  return {
    active: true,
    ready: true,
    commits,
    remaining: untested,
    steps: untested ? Math.ceil(Math.log2(untested + 1)) : 0,
    culprits: untested ? [] : [commits[low]],
  };
}

function choose() {
  if (!range) return;
  const open = [];
  for (let i = range.low + 1; i < range.high; i++) if (!range.skipped.has(i)) open.push(i);
  if (open.length) range.current = open[Math.floor(open.length / 2)];
}

function markCurrent(mark: BisectMark) {
  if (!range) return;
  const i = range.current;
  range.marks.set(i, mark);
  if (mark === "bad") range.low = i;
  else if (mark === "good") range.high = i;
  else range.skipped.add(i);
  choose();
}

let workspaces: Workspace[] = [
  {
    name: "Add order search",
    branch: "task/add-order-search",
    path: "C:\\Projects\\shop-api.workspaces\\add-order-search",
    base: "a41f9c2e0b1d",
    commits: [{ oid: "7d20b51", subject: "feat: search orders by customer" }],
    files: [
      { path: "src/routes/orders.ts", status: "M" },
      { path: "src/search/index.ts", status: "A" },
    ],
    uncommitted: 1,
    present: true,
  },
];

const workspaceDiffText = [
  "diff --git a/src/routes/orders.ts b/src/routes/orders.ts",
  "--- a/src/routes/orders.ts",
  "+++ b/src/routes/orders.ts",
  "@@ -8,6 +8,7 @@ router.get(\"/orders\", async (req, res) => {",
  "   const page = Number(req.query.page ?? 1);",
  "-  const orders = await db.orders.list(page);",
  "+  const query = String(req.query.q ?? \"\");",
  "+  const orders = await db.orders.list(page, query);",
  "   res.json(orders);",
  "@@ -24,3 +25,4 @@",
  " export default router;",
  "+// search is case-insensitive",
  "",
].join("\n");

const base64 = (text: string) => btoa(String.fromCharCode(...new TextEncoder().encode(text)));
const picture = (color: string, r: number) =>
  base64(`<svg xmlns="http://www.w3.org/2000/svg" width="240" height="160"><rect width="240" height="160" rx="16" fill="#1b1528"/><circle cx="120" cy="80" r="${r}" fill="${color}"/></svg>`);

export const stageMock = {
  safetyPreview: async (_p: string, op: SafetyOperation) => preview(op),
  safetyGuard: async (_p: string, op: SafetyOperation): Promise<string | null> => save(op.kind),
  safetyPoints: async () => points,
  safetySave: async (): Promise<string | null> => save("manual"),
  safetyRestore: async (_p: string, id: string) => {
    const point = points.find((x) => x.id === id);
    if (point && !point.branchOnly) save("restore");
    return point?.branchOnly ? point.saved.map(([name]) => name) : ["feature/payments"];
  },
  safetyDelete: async (_p: string, id: string) => {
    points = points.filter((x) => x.id !== id);
  },
  doctorRun: async (): Promise<DoctorReport> => {
    await wait(200);
    const all = ["git", "identity", "config", "remotes", "signIn", "ssh", "largeFiles", "lfs", "state", "hooks"];
    return { findings, passed: all.filter((c) => !findings.some((f) => f.check === c)) };
  },
  doctorFix: async (_p: string, key: string) => {
    findings = findings.filter((f) => f.key !== key);
  },
  bisectState: async () => search(),
  bisectStart: async () => {
    range = { low: 0, high: ids.length - 1, skipped: new Set(), marks: new Map([[0, "bad"], [ids.length - 1, "good"]]), current: 0 };
    choose();
    return search();
  },
  bisectMark: async (_p: string, mark: BisectMark) => {
    markCurrent(mark);
    return search();
  },
  bisectReset: async () => {
    range = null;
  },
  bisectTest: async (): Promise<BisectStep> => {
    await wait(300);
    const bad = !!range && range.current <= CULPRIT;
    markCurrent(bad ? "bad" : "good");
    return {
      result: { code: bad ? 1 : 0, output: bad ? "1 test failed: applies the discount to the cart total" : "48 tests passed" },
      mark: bad ? "bad" : "good",
      state: search(),
    };
  },
  commandCancel: async () => {},
  workspaceList: async () => workspaces,
  workspaceCreate: async (_p: string, name: string, from: string): Promise<Workspace> => {
    const slug = name.trim().toLowerCase().replace(/[^\p{L}\p{N}]+/gu, "-").replace(/^-|-$/g, "");
    const w: Workspace = { name: name.trim(), branch: `task/${slug}`, path: `C:\\Projects\\shop-api.workspaces\\${slug}`, base: from, commits: [], files: [], uncommitted: 0, present: true };
    workspaces = [...workspaces, w];
    return w;
  },
  workspaceDiff: async (): Promise<Diff> => ({ text: workspaceDiffText, truncated: false, binary: false }),
  workspaceTake: async () => {},
  workspaceRemove: async (_p: string, branch: string) => {
    workspaces = workspaces.filter((w) => w.branch !== branch);
    save("removeWorkspace");
  },
  workspaceTest: async (): Promise<ShellResult> => {
    await wait(400);
    return { code: 0, output: "48 tests passed" };
  },
  workspaceStart: async () => {},
  blobPair: async (_p: string, file: string): Promise<BlobPair> => {
    if (file.endsWith(".json")) {
      return {
        before: base64(JSON.stringify({ name: "shop-api", version: "1.3.2", dependencies: { express: "4.19.0" } })),
        after: base64(JSON.stringify({ name: "shop-api", version: "1.4.0", dependencies: { express: "4.21.0", stripe: "17.0.0" } }, null, 2)),
        tooLarge: false,
      };
    }
    if (file.endsWith(".csv")) {
      return { before: base64("sku,name,price\nA1,Mug,9.00\nA2,Cap,12.00\n"), after: base64("sku,name,price\nA1,Mug,9.50\nA2,Cap,12.00\nA3,Pin,3.00\n"), tooLarge: false };
    }
    return { before: picture("#7b4cf5", 40), after: picture("#f0475a", 56), tooLarge: false };
  },
  diffIgnoringSpace: async (): Promise<Diff> => ({ text: workspaceDiffText, truncated: false, binary: false }),
};
