import { api, type RepoInfo, type Status } from "$lib/api";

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
  recent = $state<RecentProject[]>([]);
  loading = $state(false);
  error = $state<string | null>(null);

  init() {
    this.recent = loadRecent();
  }

  async open(path: string) {
    this.loading = true;
    this.error = null;
    try {
      this.repo = await api.repoOpen(path);
      this.status = null;
      this.remember(this.repo);
      await this.refresh();
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  async initRepo() {
    if (!this.repo) return;
    this.loading = true;
    try {
      this.repo = await api.repoInit(this.repo.path);
      await this.refresh();
    } catch (e) {
      this.error = String(e);
    } finally {
      this.loading = false;
    }
  }

  async refresh() {
    if (!this.repo?.isRepo) return;
    try {
      this.status = await api.repoStatus(this.repo.path);
    } catch (e) {
      this.error = String(e);
    }
  }

  close() {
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
