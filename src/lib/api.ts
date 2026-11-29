import { Channel, invoke } from "@tauri-apps/api/core";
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
  /** Replace the last commit. */
  amend?: boolean;
  /** Commit only what is staged (hunks), ignoring `files`. */
  stagedOnly?: boolean;
}

export interface OperationState {
  kind: "merge" | "rebase" | "cherry-pick" | "revert" | null;
  conflicts: string[];
}

export interface RebaseCommit {
  oid: string;
  subject: string;
  author: string;
}

export interface RebaseStep {
  action: "pick" | "reword" | "squash" | "fixup" | "drop";
  oid: string;
  message?: string;
}

export interface ReflogEntry {
  oid: string;
  selector: string;
  action: string;
  time: number;
}

export interface FileCommit {
  oid: string;
  subject: string;
  author: string;
  time: number;
  path: string;
}

export interface BlameLine {
  oid: string;
  author: string;
  time: number;
  summary: string;
  line: number;
  text: string;
}

export interface Worktree {
  path: string;
  branch: string | null;
  head: string;
  main: boolean;
  locked: boolean;
}

export interface Submodule {
  path: string;
  oid: string;
  state: "ok" | "modified" | "uninitialized" | "conflict";
  describe: string | null;
}

export interface LfsInfo {
  installed: boolean;
  version: string | null;
  patterns: string[];
}

export interface LfsLock {
  id: string;
  path: string;
  owner: string;
  lockedAt: string;
}

export interface Person {
  name: string;
  email: string;
  commits: number;
}

export interface StarterFiles {
  /** Project title for README.md; leave out to skip the README. */
  readme?: string;
  description?: string;
  /** node, python, rust, go, java, dotnet, cpp, unity, web or none. */
  gitignore?: string;
  /** SPDX id in lower case: mit, apache-2.0, gpl-3.0, bsd-3-clause, mpl-2.0, unlicense. */
  license?: string;
  author?: string;
}

export interface StarterResult {
  written: string[];
  skipped: string[];
}

export interface Signing {
  enabled: boolean;
  format: "openpgp" | "ssh" | "x509";
  key: string;
}

export interface Hook {
  name: string;
  enabled: boolean;
}

export interface ConsoleResult {
  ok: boolean;
  output: string;
}

export interface SshKey {
  name: string;
  path: string;
  kind: string;
  comment: string;
  public: string;
}

export interface PullFile {
  path: string;
  status: string;
  additions: number;
  deletions: number;
  patch: string | null;
}

export interface PullDetail {
  number: number;
  title: string;
  body: string;
  author: string;
  state: string;
  draft: boolean;
  head: string;
  base: string;
  url: string;
  mergeable: boolean | null;
  files: PullFile[];
}

export interface NetConfig {
  proxy?: string;
  proxyAuth?: string;
  caFile?: string;
  offline: boolean;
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

export type Provider = "github" | "gitlab" | "gitea" | "bitbucket" | "azure";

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
  /** What the service offers; the UI hides the rest. */
  features: { issues: boolean; ci: boolean; releases: boolean; sshKeys: boolean };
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

export interface FileList {
  stamp: string;
  files: string[] | null;
}

export interface CloneOptions {
  /** Partial clone: "blob:none" (file contents on demand) or "tree:0". */
  filter?: "blob:none" | "tree:0";
  depth?: number;
  sparse?: boolean;
  singleBranch?: boolean;
}

export interface JenkinsConfig {
  url: string;
  user: string;
  hasToken: boolean;
}

export interface ScaleInfo {
  trackedFiles: number;
  partial: string | null;
  shallow: boolean;
  sparse: boolean;
  sparseFolders: string[];
  fsmonitor: boolean;
  fsmonitorSupported: boolean;
  untrackedCache: boolean;
  manyFiles: boolean;
  commitGraph: boolean;
  maintenance: boolean;
  large: boolean;
}

export type ScaleSettings = Pick<ScaleInfo, "fsmonitor" | "untrackedCache" | "manyFiles" | "commitGraph" | "maintenance">;

export interface GitProgress {
  dir: string;
  text: string;
  percent: number | null;
}

export interface RunJob {
  id: number;
  name: string;
  status: string;
  conclusion: string | null;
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

export type ToolRequest =
  | { kind: "diff"; local: string; remote: string }
  | { kind: "merge"; base: string | null; local: string; remote: string; merged: string };

export interface MergeFiles {
  merged: string;
  local: string;
  remote: string;
  base: string | null;
  name: string;
}

export interface AiPreset {
  id: string;
  label: string;
  wire: "openai" | "anthropic";
  /** Empty for a server the user names. */
  baseUrl: string;
  /** The address can be changed (local and self-hosted servers). */
  customUrl: boolean;
  needsKey: boolean;
  keyUrl: string | null;
}

export interface AiModel {
  id: string;
  name: string;
  context: number | null;
}

export interface AiMessage {
  role: "user" | "assistant";
  content: string;
}

export interface AiChatRequest {
  provider: string;
  baseUrl?: string;
  model: string;
  system?: string;
  messages: AiMessage[];
  maxTokens?: number;
}

export type AiEvent =
  | { type: "text"; text: string }
  | { type: "reasoning"; text: string }
  | { type: "done"; stopped: boolean; inputTokens: number | null; outputTokens: number | null }
  | { type: "error"; message: string };

export type SafetyOperation =
  | { kind: "reset"; target: string; mode: ResetMode }
  | { kind: "rebase"; onto: string }
  | { kind: "merge"; source: string }
  | { kind: "pull" }
  | { kind: "checkout"; target: string }
  | { kind: "forcePush" }
  | { kind: "deleteBranch"; name: string };

export interface CommitLine {
  oid: string;
  subject: string;
}

export interface SafetyPreview {
  operation: SafetyOperation["kind"];
  lost: CommitLine[];
  incoming: CommitLine[];
  rewritten: number;
  changed: string[];
  atRisk: string[];
  conflicts: string[];
  risky: boolean;
}

export interface RecoveryPoint {
  id: string;
  operation: string;
  time: number;
  branch: string | null;
  head: string;
  files: number;
  saved: [string, string][];
  branchOnly: boolean;
}

export interface DoctorFinding {
  key: string;
  check: string;
  level: "error" | "warn" | "info";
  subject: string;
  commands: string[];
}

export interface DoctorReport {
  findings: DoctorFinding[];
  passed: string[];
}

export type BisectMark = "good" | "bad" | "skip";

export interface BisectCommit {
  oid: string;
  short: string;
  subject: string;
  author: string;
  time: number;
  mark: BisectMark | null;
  suspect: boolean;
  current: boolean;
}

export interface BisectState {
  active: boolean;
  commits: BisectCommit[];
  remaining: number;
  steps: number;
  culprits: BisectCommit[];
  ready: boolean;
}

export interface ShellResult {
  code: number;
  output: string;
}

export interface BisectStep {
  result: ShellResult;
  mark: BisectMark | null;
  state: BisectState;
}

export interface Workspace {
  name: string;
  branch: string;
  path: string;
  base: string;
  commits: CommitLine[];
  files: { path: string; status: string }[];
  uncommitted: number;
  present: boolean;
}

export interface BlobPair {
  before: string | null;
  after: string | null;
  tooLarge: boolean;
}

const real = {
  safetyPreview: (path: string, operation: SafetyOperation) => invoke<SafetyPreview>("safety_preview", { path, operation }),
  /** Saves a recovery point for `operation`; null in a repository without commits. */
  safetyGuard: (path: string, operation: SafetyOperation) => invoke<string | null>("safety_guard", { path, operation }),
  safetyPoints: (path: string) => invoke<RecoveryPoint[]>("safety_points", { path }),
  safetySave: (path: string) => invoke<string | null>("safety_save", { path }),
  safetyRestore: (path: string, id: string) => invoke<string[]>("safety_restore", { path, id }),
  safetyDelete: (path: string, id: string) => invoke<void>("safety_delete", { path, id }),
  doctorRun: (path: string) => invoke<DoctorReport>("doctor_run", { path }),
  doctorFix: (path: string, key: string) => invoke<void>("doctor_fix", { path, key }),
  bisectState: (path: string) => invoke<BisectState>("bisect_state", { path }),
  bisectStart: (path: string, bad: string, good: string) => invoke<BisectState>("bisect_start", { path, bad, good }),
  bisectMark: (path: string, mark: BisectMark) => invoke<BisectState>("bisect_mark", { path, mark }),
  bisectReset: (path: string) => invoke<void>("bisect_reset", { path }),
  bisectTest: (path: string, command: string, runId: string) => invoke<BisectStep>("bisect_test", { path, command, runId }),
  commandCancel: (runId: string) => invoke<void>("command_cancel", { runId }),
  workspaceList: (path: string) => invoke<Workspace[]>("workspace_list", { path }),
  workspaceCreate: (path: string, name: string, base: string) => invoke<Workspace>("workspace_create", { path, name, base }),
  workspaceDiff: (path: string, branch: string, file: string) => invoke<Diff>("workspace_diff", { path, branch, file }),
  workspaceTake: (path: string, branch: string, files: string[]) => invoke<void>("workspace_take", { path, branch, files }),
  workspaceRemove: (path: string, branch: string, deleteBranch: boolean) =>
    invoke<void>("workspace_remove", { path, branch, deleteBranch }),
  workspaceTest: (path: string, branch: string, command: string, runId: string) =>
    invoke<ShellResult>("workspace_test", { path, branch, command, runId }),
  workspaceStart: (path: string, branch: string, command: string) => invoke<void>("workspace_start", { path, branch, command }),
  /** Both versions of a file: a commit's change, or HEAD against the working tree. */
  blobPair: (path: string, file: string, oldFile?: string, oid?: string) => invoke<BlobPair>("blob_pair", { path, file, oldFile, oid }),
  diffIgnoringSpace: (path: string, file: string, oid?: string) => invoke<Diff>("diff_ignoring_space", { path, file, oid }),

  repoStashes: (path: string) => invoke<Stash[]>("repo_stashes", { path }),
  gitCommandLog: () => invoke<CommandEntry[]>("git_command_log"),
  repoCommit: (path: string, plans: CommitPlan[]) =>
    invoke<CommitResult[]>("repo_commit", { path, plans }),
  gitInfo: () => invoke<GitBinary | null>("git_info"),
  /** Windows: downloads MinGit, checks its published SHA-256 and keeps it for Grafit. */
  mingitInstall: () => invoke<GitBinary>("mingit_install"),
  repoOpen: (path: string) => invoke<RepoInfo>("repo_open", { path }),
  repoInit: (path: string, defaultBranch = "main") =>
    invoke<RepoInfo>("repo_init", { path, defaultBranch }),
  repoStatus: (path: string) => invoke<Status>("repo_status", { path }),
  repoClone: (url: string, parent: string, options?: CloneOptions) => invoke<RepoInfo>("repo_clone", { url, parent, options }),
  /** Tracked files; `files` is null when `known` is still the current index stamp. */
  repoFiles: (path: string, known?: string) => invoke<FileList>("repo_files", { path, known }),
  repoLog: (path: string, limit = 400, skip = 0) => invoke<Commit[]>("repo_log", { path, limit, skip }),
  scaleInfo: (path: string) => invoke<ScaleInfo>("scale_info", { path }),
  scaleApply: (path: string, settings: ScaleSettings) => invoke<ScaleInfo>("scale_apply", { path, settings }),
  sparseSet: (path: string, folders: string[]) => invoke<ScaleInfo>("sparse_set", { path, folders }),
  repoFolders: (path: string, parent?: string) => invoke<string[]>("repo_folders", { path, parent }),
  repoUnshallow: (path: string) => invoke<ScaleInfo>("repo_unshallow", { path }),
  jenkinsConfig: (path: string) => invoke<JenkinsConfig | null>("jenkins_config", { path }),
  /** An empty url removes the setup; a missing token keeps the saved one. */
  jenkinsConfigure: (path: string, url: string, user: string, token?: string) =>
    invoke<JenkinsConfig | null>("jenkins_configure", { path, url, user, token }),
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
  hostingRunJobs: (path: string, run: number) => invoke<RunJob[]>("hosting_run_jobs", { path, run }),
  hostingJobLog: (path: string, run: number, job: number) => invoke<string>("hosting_job_log", { path, run, job }),
  hostingReleases: (path: string) => invoke<Release[]>("hosting_releases", { path }),
  hostingCreatePull: (path: string, pull: NewPull) => invoke<string>("hosting_create_pull", { path, pull }),
  hostingUserRepos: (accountId: string) => invoke<RemoteRepoSummary[]>("hosting_user_repos", { accountId }),
  hostingPublish: (path: string, accountId: string, repo: NewRepo) =>
    invoke<string>("hosting_publish", { path, accountId, repo }),
  hostingPullDetail: (path: string, number: number) => invoke<PullDetail>("hosting_pull_detail", { path, number }),
  hostingReview: (path: string, number: number, event: "approve" | "request_changes" | "comment", body: string) =>
    invoke<void>("hosting_review", { path, number, event, body }),
  hostingLineComment: (path: string, number: number, file: string, line: number, side: "new" | "old", body: string) =>
    invoke<void>("hosting_line_comment", { path, number, file, line, side, body }),
  hostingMerge: (path: string, number: number, method: "merge" | "squash" | "rebase") =>
    invoke<void>("hosting_merge", { path, number, method }),
  hostingAddSshKey: (accountId: string, title: string, key: string) =>
    invoke<void>("hosting_add_ssh_key", { accountId, title, key }),

  fileDiff: (path: string, file: string, staged: boolean) => invoke<string>("file_diff", { path, file, staged }),
  patchApply: (path: string, patch: string, cached: boolean, reverse: boolean) =>
    invoke<void>("patch_apply", { path, patch, cached, reverse }),
  operationState: (path: string) => invoke<OperationState>("operation_state", { path }),
  operationContinue: (path: string) => invoke<void>("operation_continue", { path }),
  conflictRead: (path: string, file: string) => invoke<string>("conflict_read", { path, file }),
  conflictResolve: (path: string, file: string, content: string) => invoke<void>("conflict_resolve", { path, file, content }),
  conflictTake: (path: string, file: string, side: "ours" | "theirs") => invoke<void>("conflict_take", { path, file, side }),
  branchMerge: (path: string, name: string, noFf: boolean) => invoke<void>("branch_merge", { path, name, noFf }),
  branchRebase: (path: string, name: string) => invoke<void>("branch_rebase", { path, name }),
  rebaseCommits: (path: string, base: string) => invoke<RebaseCommit[]>("rebase_commits", { path, base }),
  rebaseRun: (path: string, base: string, steps: RebaseStep[]) => invoke<void>("rebase_run", { path, base, steps }),
  repoReflog: (path: string) => invoke<ReflogEntry[]>("repo_reflog", { path }),
  fileHistory: (path: string, file: string) => invoke<FileCommit[]>("file_history", { path, file }),
  fileBlame: (path: string, file: string) => invoke<BlameLine[]>("file_blame", { path, file }),
  repoWorktrees: (path: string) => invoke<Worktree[]>("repo_worktrees", { path }),
  worktreeAdd: (path: string, dir: string, branch: string, create: boolean) =>
    invoke<void>("worktree_add", { path, dir, branch, create }),
  worktreeRemove: (path: string, dir: string, force: boolean) => invoke<void>("worktree_remove", { path, dir, force }),
  repoSubmodules: (path: string) => invoke<Submodule[]>("repo_submodules", { path }),
  submodulesUpdate: (path: string) => invoke<string>("submodules_update", { path }),
  lfsInfo: (path: string) => invoke<LfsInfo>("lfs_info", { path }),
  lfsTrack: (path: string, pattern: string, untrack: boolean) => invoke<void>("lfs_track", { path, pattern, untrack }),
  lfsPull: (path: string) => invoke<string>("lfs_pull", { path }),
  lfsLocks: (path: string) => invoke<LfsLock[]>("lfs_locks", { path }),
  lfsLock: (path: string, file: string, unlock: boolean, force = false) =>
    invoke<void>("lfs_lock", { path, file, unlock, force }),
  repoPeople: (path: string) => invoke<Person[]>("repo_people", { path }),
  commitTemplate: (path: string) => invoke<string | null>("commit_template", { path }),
  repoStarterFiles: (path: string, files: StarterFiles) => invoke<StarterResult>("repo_starter_files", { path, files }),
  signingGet: (path: string) => invoke<Signing>("signing_get", { path }),
  signingSet: (path: string, signing: Signing) => invoke<void>("signing_set", { path, signing }),
  repoHooks: (path: string) => invoke<Hook[]>("repo_hooks", { path }),
  hookToggle: (path: string, name: string, enable: boolean) => invoke<void>("hook_toggle", { path, name, enable }),
  patchCreate: (path: string, oid: string, dest: string) => invoke<string[]>("patch_create", { path, oid, dest }),
  patchApplyFile: (path: string, file: string) => invoke<string>("patch_apply_file", { path, file }),
  gitConsole: (path: string, line: string) => invoke<ConsoleResult>("git_console", { path, line }),

  adminPolicy: () => invoke<Record<string, unknown> | null>("admin_policy"),
  saveText: (path: string, text: string) => invoke<void>("save_text", { path, text }),
  revealFolder: (path: string) => invoke<void>("reveal_folder", { path }),
  openInEditor: (path: string, editor: string, file?: string, line?: number) =>
    invoke<void>("open_in_editor", { path, editor, file, line }),
  installedEditors: () => invoke<string[]>("installed_editors"),
  openTerminal: (path: string) => invoke<void>("open_terminal", { path }),
  sshKeys: () => invoke<SshKey[]>("ssh_keys"),
  sshGenerate: (comment: string, passphrase?: string, securityKey = false) =>
    invoke<SshKey>("ssh_generate", { comment, passphrase, securityKey }),
  netConfigure: (config: NetConfig) => invoke<void>("net_configure", { config }),

  /** Set when git started Grafit as its difftool or mergetool. */
  toolRequest: () => invoke<ToolRequest | null>("tool_request"),
  toolDiff: () => invoke<Diff>("tool_diff"),
  toolMergeFiles: () => invoke<MergeFiles>("tool_merge_files"),
  toolMergeSave: (text: string) => invoke<void>("tool_merge_save", { text }),
  toolClose: () => invoke<void>("tool_close"),
  toolSetup: (enable: boolean) => invoke<{ difftool: boolean; mergetool: boolean }>("tool_setup", { enable }),
  toolSetupStatus: () => invoke<{ difftool: boolean; mergetool: boolean }>("tool_setup_status"),

  aiPresets: () => invoke<AiPreset[]>("ai_presets"),
  aiKeyStatus: (provider: string) => invoke<boolean>("ai_key_status", { provider }),
  /** Saves the key in the OS keychain; an empty key removes it. */
  aiKeySet: (provider: string, key: string | null) => invoke<void>("ai_key_set", { provider, key }),
  aiModels: (provider: string, baseUrl?: string) => invoke<AiModel[]>("ai_models", { provider, baseUrl }),
  /** Streams an answer; resolves once it is complete, failed or stopped. */
  aiChat: (id: string, request: AiChatRequest, onEvent: (e: AiEvent) => void) => {
    const channel = new Channel<AiEvent>();
    channel.onmessage = onEvent;
    return invoke<void>("ai_chat", { id, request, onEvent: channel });
  },
  aiCancel: (id: string) => invoke<void>("ai_cancel", { id }),
};

export type Api = typeof real;

/** The UI runs in a plain browser: the live web demo, development and screenshots. */
export const isDemo = !isTauri;

// In a plain browser a demo backend stands in for Rust, so the web demo works without a real repository.
export const api: Api = isDemo ? mock : real;
