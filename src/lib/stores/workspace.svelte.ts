import { api, type PullMode } from "$lib/api";
import { project } from "$lib/stores/project.svelte";
import { settings } from "$lib/stores/settings.svelte";

export interface RepoGroup {
  id: string;
  name: string;
  paths: string[];
}

export interface GroupRun {
  path: string;
  name: string;
  state: "waiting" | "running" | "ok" | "failed";
  message?: string;
}

const KEY = "grafit.workspace.v1";
/** Network commands for a group run side by side, but not all at once. */
const PARALLEL = 3;

const base = (p: string) => p.split(/[\\/]/).filter(Boolean).pop() ?? p;
const lastLine = (s: string) => s.trim().split("\n").filter(Boolean).pop() ?? "";

class Workspace {
  /** Repositories open as tabs, in tab order. */
  tabs = $state<string[]>([]);
  groups = $state<RepoGroup[]>([]);
  /** The group sync shown in the progress dialog. */
  run = $state<{ id: string; action: "fetch" | "pull"; items: GroupRun[] } | null>(null);

  init() {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as { tabs?: string[]; groups?: RepoGroup[] };
      this.tabs = saved.tabs ?? [];
      this.groups = saved.groups ?? [];
    } catch {
      /* a fresh start */
    }
  }

  #save() {
    try {
      localStorage.setItem(KEY, JSON.stringify({ tabs: this.tabs, groups: this.groups }));
    } catch {
      /* tabs and groups are a convenience */
    }
  }

  name(path: string) {
    return project.recent.find((r) => r.path === path)?.name ?? base(path);
  }

  /** Called when a repository opens: it gets a tab next to the current one. */
  noteOpened(path: string, after?: string) {
    if (this.tabs.includes(path)) return;
    const i = after ? this.tabs.indexOf(after) : -1;
    this.tabs = i >= 0 ? [...this.tabs.slice(0, i + 1), path, ...this.tabs.slice(i + 1)] : [...this.tabs, path];
    this.#save();
  }

  async activate(path: string) {
    if (project.repo?.path === path) return;
    await project.open(path);
  }

  async closeTab(path: string) {
    const i = this.tabs.indexOf(path);
    if (i < 0) return;
    this.tabs = this.tabs.filter((p) => p !== path);
    this.#save();
    if (project.repo?.path !== path) return;
    const next = this.tabs[Math.min(i, this.tabs.length - 1)];
    if (next) await project.open(next);
    else project.close();
  }

  async cycle(step: 1 | -1) {
    if (this.tabs.length < 2) return;
    const i = Math.max(0, this.tabs.indexOf(project.repo?.path ?? ""));
    await this.activate(this.tabs[(i + step + this.tabs.length) % this.tabs.length]);
  }

  move(from: number, to: number) {
    const t = [...this.tabs];
    const [p] = t.splice(from, 1);
    t.splice(to, 0, p);
    this.tabs = t;
    this.#save();
  }

  // ---- groups ----

  addGroup(name: string, paths: string[] = []) {
    const g: RepoGroup = { id: Math.random().toString(36).slice(2, 10), name: name.trim(), paths: [...new Set(paths)] };
    this.groups = [...this.groups, g];
    this.#save();
    return g;
  }

  renameGroup(id: string, name: string) {
    this.groups = this.groups.map((g) => (g.id === id ? { ...g, name: name.trim() || g.name } : g));
    this.#save();
  }

  removeGroup(id: string) {
    this.groups = this.groups.filter((g) => g.id !== id);
    this.#save();
  }

  toggleInGroup(id: string, path: string) {
    this.groups = this.groups.map((g) =>
      g.id !== id ? g : { ...g, paths: g.paths.includes(path) ? g.paths.filter((p) => p !== path) : [...g.paths, path] },
    );
    this.#save();
  }

  /** Opens every repository of the group as tabs and shows the first. */
  async openGroup(id: string) {
    const g = this.groups.find((x) => x.id === id);
    if (!g?.paths.length) return;
    for (const p of g.paths) this.noteOpened(p);
    await project.open(g.paths[0]);
  }

  /** Fetches or pulls every repository of the group, a few at a time. */
  async syncGroup(id: string, action: "fetch" | "pull", mode: PullMode = settings.pullMode) {
    const g = this.groups.find((x) => x.id === id);
    if (!g?.paths.length || this.running) return;
    const items: GroupRun[] = g.paths.map((path) => ({ path, name: this.name(path), state: "waiting" }));
    this.run = { id: g.id, action, items };
    const queue = [...this.run.items];
    const worker = async () => {
      for (let item = queue.shift(); item; item = queue.shift()) {
        item.state = "running";
        try {
          const r = action === "fetch" ? await api.repoFetch(item.path) : await api.repoPull(item.path, mode);
          item.state = "ok";
          item.message = lastLine(r.output);
        } catch (e) {
          item.state = "failed";
          item.message = e instanceof Error ? e.message : String(e);
        }
      }
    };
    await Promise.all(Array.from({ length: Math.min(PARALLEL, queue.length) }, worker));
    // The open repository changed on disk too.
    if (project.repo && g.paths.includes(project.repo.path)) {
      await project.refresh();
      project.revision++;
    }
  }

  get running() {
    return !!this.run?.items.some((i) => i.state === "waiting" || i.state === "running");
  }
}

export const workspace = new Workspace();
