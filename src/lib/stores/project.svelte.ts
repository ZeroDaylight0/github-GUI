import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { api, isTauri, type RepoInfo, type Status } from "$lib/api";
import { settings } from "$lib/stores/settings.svelte";

export interface RecentProject {
  path: string;
  name: string;
  openedAt: number;
}

const RECENT_KEY = "grafit.recent.v1";
const RECENT_LIMIT = 12;

function loadRecent(): RecentProject[] {
  try {
    return JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]") as RecentProject[];
  } catch {
    return [];
  }
}

class Project {
  repo = $state<RepoInfo | null>(null);
  status = $state<Status | null>(null);
  /** Every tracked or not-ignored file in the project, changed or not. */
  allFiles = $state<string[]>([]);
  recent = $state<RecentProject[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);

  #refreshing = false;
  #queued = false;

  init() {
    this.recent = loadRecent();
    if (isTauri) {
      listen<string>("repo-changed", (e) => {
        if (e.payload === this.repo?.path) this.refresh();
      });
    }
  }

  /** Re-applies the watcher after the "watch folder" setting changes. */
  rewatch() {
    this.watch();
  }

  private watch() {
    if (!isTauri) return;
    if (this.repo?.isRepo && settings.autoRefresh) invoke("watch_repo", { path: this.repo.path }).catch(() => {});
    else invoke("unwatch_repo").catch(() => {});
  }

  async open(path: string) {
    this.loading = true;
    this.error = null;
    try {
      this.repo = await api.repoOpen(path);
      this.status = null;
      this.allFiles = [];
      this.remember(this.repo);
      this.watch();
      await this.refresh();
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  /** Clones `url` into a new folder under `parent` and opens it. */
  async clone(url: string, parent: string): Promise<boolean> {
    this.loading = true;
    this.error = null;
    try {
      const repo = await api.repoClone(url, parent);
      await this.open(repo.path);
      return true;
    } catch (e) {
      this.error = String(e);
      return false;
    } finally {
      this.loading = false;
    }
  }

  /** Opens a folder and initializes Git there if it has none yet. */
  async createLocal(path: string) {
    await this.open(path);
    if (this.repo && !this.repo.isRepo && !this.repo.parentRepo) await this.initRepo();
  }

  async initRepo() {
    if (!this.repo) return;
    this.loading = true;
    try {
      this.repo = await api.repoInit(this.repo.path, settings.defaultBranch);
      this.watch();
      await this.refresh();
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  /** Coalesces bursts of refresh requests (watcher events) into at most one in flight + one queued. */
  async refresh() {
    if (!this.repo?.isRepo) return;
    if (this.#refreshing) {
      this.#queued = true;
      return;
    }
    this.#refreshing = true;
    try {
      do {
        this.#queued = false;
        const path: string = this.repo.path;
        const [status, files] = await Promise.all([api.repoStatus(path), api.repoFiles(path)]);
        if (this.repo?.path === path) {
          this.status = status;
          this.allFiles = files;
        }
      } while (this.#queued && this.repo?.isRepo);
    } catch (e) {
      this.error = String(e);
    } finally {
      this.#refreshing = false;
    }
  }

  close() {
    if (isTauri) invoke("unwatch_repo").catch(() => {});
    this.repo = null;
    this.status = null;
    this.error = null;
  }

  forget(path: string) {
    this.recent = this.recent.filter((p) => p.path !== path);
    this.persist();
  }

  private remember(repo: RepoInfo) {
    const entry: RecentProject = { path: repo.path, name: repo.name, openedAt: Date.now() };
    this.recent = [entry, ...this.recent.filter((p) => p.path !== repo.path)].slice(0, RECENT_LIMIT);
    this.persist();
  }

  private persist() {
    try {
      localStorage.setItem(RECENT_KEY, JSON.stringify(this.recent));
    } catch {
      /* recent list is a convenience only */
    }
  }
}

export const project = new Project();
