import { invoke } from "@tauri-apps/api/core";
import { mock } from "./mock";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface GitBinary {
  path: string;
  version: string;
  source: "system" | "bundled";
}

export interface Remote {
  name: string;
  url: string;
}

export interface RepoInfo {
  path: string;
  name: string;
  isRepo: boolean;
  parentRepo: string | null;
  remotes: Remote[];
}

export type ChangeKind =
  | "added"
  | "modified"
  | "deleted"
  | "renamed"
  | "copied"
  | "untracked"
  | "conflicted"
  | "typechanged"
  /** UI only: a project file with no pending change. */
  | "unchanged";

export interface FileChange {
  path: string;
  origPath: string | null;
  kind: ChangeKind;
  staged: boolean;
  unstaged: boolean;
  size: number | null;
}

export interface BranchState {
  head: string | null;
  oid: string | null;
  upstream: string | null;
  ahead: number;
  behind: number;
  detached: boolean;
  unborn: boolean;
}

export interface Status {
  branch: BranchState;
  files: FileChange[];
}

export interface CommitPlan {
  message: string;
  description?: string;
  files: string[];
}

export interface CommitResult {
  oid: string;
  message: string;
  files: number;
}

export interface Commit {
  oid: string;
  parents: string[];
  author: string;
  email: string;
  /** Unix seconds. */
  time: number;
  subject: string;
  refs: string[];
}

export interface Branch {
  name: string;
  remote: boolean;
  current: boolean;
  upstream: string | null;
  oid: string;
}

export interface CommitFile {
  path: string;
  status: string;
  additions: number | null;
  deletions: number | null;
}

export interface Diff {
  text: string;
  truncated: boolean;
  binary: boolean;
}

export interface Stash {
  name: string;
  message: string;
  time: number;
}

export interface CommandEntry {
  id: number;
  at: number;
  dir: string;
  command: string;
  millis: number;
  ok: boolean;
  error: string | null;
}

export type Provider = "github" | "gitlab" | "gitea";

export interface Account {
  id: string;
  provider: Provider;
  host: string;
  login: string;
  name: string | null;
  isDefault: boolean;
}

export interface DeviceCode {
  deviceCode: string;
  userCode: string;
  verificationUri: string;
  interval: number;
  expiresIn: number;
}

export type DevicePoll = { state: "pending"; slowDown: boolean } | { state: "done"; account: Account };

export interface SyncResult {
  output: string;
}

export type PullMode = "ffOnly" | "merge" | "rebase";
export type ResetMode = "soft" | "mixed" | "hard";
export type StashAction = "apply" | "pop" | "drop";

export interface Tag {
  name: string;
  oid: string;
  message: string;
  time: number;
}

export interface HostedRepo {
  provider: Provider;
  host: string;
  owner: string;
  name: string;
  webUrl: string;
  account: string | null;
}

export interface Label {
  name: string;
  color: string;
}

export interface PullRequest {
  number: number;
  title: string;
  author: string;
  state: string;
  draft: boolean;
  head: string;
  base: string;
  updatedAt: string;
  url: string;
  labels: Label[];
}

export interface Issue {
  number: number;
  title: string;
  author: string;
  state: string;
  comments: number;
  updatedAt: string;
  url: string;
  labels: Label[];
}

export interface WorkflowRun {
  id: number;
  name: string;
  title: string;
  branch: string;
  event: string;
  status: string;
  conclusion: string | null;
  sha: string;
  createdAt: string;
  url: string;
}

export interface Release {
  tag: string;
  name: string;
  draft: boolean;
  prerelease: boolean;
  publishedAt: string | null;
  url: string;
  assets: number;
  downloads: number;
}

export interface RemoteRepoSummary {
  fullName: string;
  description: string | null;
  private: boolean;
  cloneUrl: string;
  updatedAt: string;
  stars: number;
}

export interface NewRepo {
  name: string;
  description?: string;
  private: boolean;
  org?: string;
}

export interface NewPull {
  title: string;
  body?: string;
  head: string;
  base: string;
  draft: boolean;
}

const real = {
  repoStashes: (path: string) => invoke<Stash[]>("repo_stashes", { path }),
  gitCommandLog: () => invoke<CommandEntry[]>("git_command_log"),
  repoCommit: (path: string, plans: CommitPlan[]) =>
    invoke<CommitResult[]>("repo_commit", { path, plans }),
  gitInfo: () => invoke<GitBinary | null>("git_info"),
  repoOpen: (path: string) => invoke<RepoInfo>("repo_open", { path }),
  repoInit: (path: string, defaultBranch = "main") =>
    invoke<RepoInfo>("repo_init", { path, defaultBranch }),
  repoStatus: (path: string) => invoke<Status>("repo_status", { path }),
  repoClone: (url: string, parent: string) => invoke<RepoInfo>("repo_clone", { url, parent }),
  repoFiles: (path: string) => invoke<string[]>("repo_files", { path }),
  repoLog: (path: string, limit = 400) => invoke<Commit[]>("repo_log", { path, limit }),
  repoBranches: (path: string) => invoke<Branch[]>("repo_branches", { path }),
  branchCheckout: (path: string, name: string) => invoke<void>("branch_checkout", { path, name }),
  branchCreate: (path: string, name: string, checkout: boolean, start?: string) =>
    invoke<void>("branch_create", { path, name, checkout, start }),
  branchDelete: (path: string, name: string, force: boolean) =>
    invoke<void>("branch_delete", { path, name, force }),
  commitFiles: (path: string, oid: string) => invoke<CommitFile[]>("commit_files", { path, oid }),
  commitDiff: (path: string, oid: string, file: string, full = false) =>
    invoke<Diff>("commit_diff", { path, oid, file, full }),

  accountsList: () => invoke<Account[]>("accounts_list"),
  accountAdd: (provider: Provider, host: string, token: string) =>
    invoke<Account>("account_add", { provider, host, token }),
  accountRemove: (id: string) => invoke<void>("account_remove", { id }),
  accountSetDefault: (id: string) => invoke<void>("account_set_default", { id }),
  githubClientId: () => invoke<string | null>("github_client_id"),
  githubWebAvailable: () => invoke<boolean>("github_web_available"),
  githubWebSignin: () => invoke<Account>("github_web_signin"),
  githubWebCancel: () => invoke<void>("github_web_cancel"),
  githubDeviceStart: (host: string, clientId?: string) =>
    invoke<DeviceCode>("github_device_start", { host, clientId }),
  githubDevicePoll: (host: string, deviceCode: string, clientId?: string) =>
    invoke<DevicePoll>("github_device_poll", { host, deviceCode, clientId }),

  repoFetch: (path: string) => invoke<SyncResult>("repo_fetch", { path }),
  repoPull: (path: string, mode: PullMode) => invoke<SyncResult>("repo_pull", { path, mode }),
  repoPush: (path: string, force = false, tags = true) => invoke<SyncResult>("repo_push", { path, force, tags }),
  tagPush: (path: string, name: string) => invoke<SyncResult>("tag_push", { path, name }),

  filesStage: (path: string, files: string[]) => invoke<void>("files_stage", { path, files }),
  filesUnstage: (path: string, files: string[]) => invoke<void>("files_unstage", { path, files }),
  filesDiscard: (path: string, items: { path: string; untracked: boolean }[]) =>
    invoke<void>("files_discard", { path, items }),
  worktreeDiff: (path: string, file: string, untracked: boolean, full = false) =>
    invoke<Diff>("worktree_diff", { path, file, untracked, full }),
  commitUndo: (path: string) => invoke<void>("commit_undo", { path }),
  commitAmend: (path: string, message: string) => invoke<void>("commit_amend", { path, message }),
  commitRevert: (path: string, oid: string) => invoke<void>("commit_revert", { path, oid }),
  commitCherryPick: (path: string, oid: string) => invoke<void>("commit_cherry_pick", { path, oid }),
  repoReset: (path: string, oid: string, mode: ResetMode) => invoke<void>("repo_reset", { path, oid, mode }),
  operationAbort: (path: string) => invoke<void>("operation_abort", { path }),
  repoTags: (path: string) => invoke<Tag[]>("repo_tags", { path }),
  tagCreate: (path: string, name: string, oid: string, message?: string) =>
    invoke<void>("tag_create", { path, name, oid, message }),
  tagDelete: (path: string, name: string) => invoke<void>("tag_delete", { path, name }),
  stashPush: (path: string, message: string | undefined, untracked: boolean) =>
    invoke<void>("stash_push", { path, message, untracked }),
  stashAction: (path: string, name: string, action: StashAction) =>
    invoke<void>("stash_action", { path, name, action }),
  remoteAdd: (path: string, name: string, url: string) => invoke<RepoInfo>("remote_add", { path, name, url }),

  hostingRepo: (path: string) => invoke<HostedRepo>("hosting_repo", { path }),
  hostingPulls: (path: string, filter: string) => invoke<PullRequest[]>("hosting_pulls", { path, filter }),
  hostingIssues: (path: string, filter: string) => invoke<Issue[]>("hosting_issues", { path, filter }),
  hostingRuns: (path: string) => invoke<WorkflowRun[]>("hosting_runs", { path }),
  hostingReleases: (path: string) => invoke<Release[]>("hosting_releases", { path }),
  hostingCreatePull: (path: string, pull: NewPull) => invoke<string>("hosting_create_pull", { path, pull }),
  hostingUserRepos: (accountId: string) => invoke<RemoteRepoSummary[]>("hosting_user_repos", { accountId }),
  hostingPublish: (path: string, accountId: string, repo: NewRepo) =>
    invoke<string>("hosting_publish", { path, accountId, repo }),
};

export type Api = typeof real;

/** The UI runs in a plain browser: the live web demo, development and screenshots. */
export const isDemo = !isTauri;

// In a plain browser a demo backend stands in for Rust, so the web demo works without a real repository.
export const api: Api = isDemo ? mock : real;
