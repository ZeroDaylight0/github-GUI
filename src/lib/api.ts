import { invoke } from "@tauri-apps/api/core";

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

export const api = {
  repoCommit: (path: string, plans: CommitPlan[]) =>
    invoke<CommitResult[]>("repo_commit", { path, plans }),
  gitInfo: () => invoke<GitBinary | null>("git_info"),
  repoOpen: (path: string) => invoke<RepoInfo>("repo_open", { path }),
  repoInit: (path: string, defaultBranch = "main") =>
    invoke<RepoInfo>("repo_init", { path, defaultBranch }),
  repoStatus: (path: string) => invoke<Status>("repo_status", { path }),
  repoFiles: (path: string) => invoke<string[]>("repo_files", { path }),
};
