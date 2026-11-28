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
  branchCreate: (path: string, name: string, checkout: boolean) =>
    invoke<void>("branch_create", { path, name, checkout }),
  branchDelete: (path: string, name: string, force: boolean) =>
    invoke<void>("branch_delete", { path, name, force }),
  commitFiles: (path: string, oid: string) => invoke<CommitFile[]>("commit_files", { path, oid }),
  commitDiff: (path: string, oid: string, file: string, full = false) =>
    invoke<Diff>("commit_diff", { path, oid, file, full }),
};

export type Api = typeof real;

// In a plain browser (UI development, screenshots, tests) a demo backend stands in for Rust.
export const api: Api = !isTauri && import.meta.env.DEV ? mock : real;
