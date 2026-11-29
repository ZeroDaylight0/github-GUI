import { settings, type CommitMode } from "./settings.svelte";

export interface QueuedCommit {
  id: number;
  message: string;
  description: string;
  files: string[];
}

/**
 * The commit being prepared: the mode and, for separate commits, the queue of
 * commits already composed. Lives outside the panels so the file list can mark
 * files that are already assigned to a commit.
 */
class CommitDraft {
  mode = $state<CommitMode>("single");
  queue = $state<QueuedCommit[]>([]);
  /** A message offered from elsewhere (the assistant); the commit panel picks it up. */
  suggestion = $state<{ message: string; description: string; n: number } | null>(null);
  #nextId = 1;
  #repo: string | null = null;

  /** Path → commit number (1-based) for every queued file. */
  assigned = $derived.by(() => {
    const map = new Map<string, number>();
    this.queue.forEach((c, i) => c.files.forEach((f) => map.set(f, i + 1)));
    return map;
  });

  /** Starts fresh when another repository is opened. */
  forRepo(path: string) {
    if (this.#repo === path) return;
    this.#repo = path;
    this.queue = [];
    this.mode = settings.commitMode;
  }

  /** Fills the commit form with a full message: first line, blank line, body. */
  suggest(text: string) {
    const [first = "", ...rest] = text.trim().split("\n");
    this.suggestion = { message: first.trim(), description: rest.join("\n").trim(), n: (this.suggestion?.n ?? 0) + 1 };
  }

  setMode(mode: CommitMode) {
    this.mode = mode;
  }

  add(message: string, description: string, files: string[]) {
    const taken = this.assigned;
    const fresh = files.filter((f) => !taken.has(f));
    if (!message.trim() || fresh.length === 0) return;
    this.queue = [...this.queue, { id: this.#nextId++, message: message.trim(), description: description.trim(), files: fresh }];
  }

  /** Puts files into an existing queued commit, taking them out of any other one. */
  assignTo(id: number, files: string[]) {
    const set = new Set(files);
    this.queue = this.queue
      .map((c) => (c.id === id ? { ...c, files: [...c.files.filter((f) => !set.has(f)), ...files] } : { ...c, files: c.files.filter((f) => !set.has(f)) }))
      .filter((c) => c.files.length > 0);
  }

  update(id: number, patch: Partial<Pick<QueuedCommit, "message" | "description">>) {
    this.queue = this.queue.map((c) => (c.id === id ? { ...c, ...patch } : c));
  }

  remove(id: number) {
    this.queue = this.queue.filter((c) => c.id !== id);
  }

  removeFile(path: string) {
    this.queue = this.queue
      .map((c) => ({ ...c, files: c.files.filter((f) => f !== path) }))
      .filter((c) => c.files.length > 0);
  }

  move(id: number, delta: -1 | 1) {
    const i = this.queue.findIndex((c) => c.id === id);
    const j = i + delta;
    if (i < 0 || j < 0 || j >= this.queue.length) return;
    const next = [...this.queue];
    [next[i], next[j]] = [next[j], next[i]];
    this.queue = next;
  }

  /** Drops files that no longer have changes (committed elsewhere, reverted). */
  prune(changed: Set<string>) {
    const stale = this.queue.some((c) => c.files.some((f) => !changed.has(f)));
    if (!stale) return;
    this.queue = this.queue
      .map((c) => ({ ...c, files: c.files.filter((f) => changed.has(f)) }))
      .filter((c) => c.files.length > 0);
  }

  clear() {
    this.queue = [];
  }
}

export const draft = new CommitDraft();
