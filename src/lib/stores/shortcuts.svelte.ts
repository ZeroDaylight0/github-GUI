export type ActionId =
  | "openSettings"
  | "openFolder"
  | "refresh"
  | "commit"
  | "focusSearch"
  | "toggleTheme"
  | "toggleMode"
  | "toggleLanguage"
  | "tabChanges"
  | "tabHistory"
  | "tabBranches"
  | "palette"
  | "fetch"
  | "pull"
  | "push"
  | "goHome"
  | "aiChat"
  | "nextTab"
  | "prevTab"
  | "closeTab"
  | "closeOverlay";

export const defaultShortcuts: Record<ActionId, string> = {
  openSettings: "Ctrl+,",
  openFolder: "Ctrl+O",
  refresh: "F5",
  commit: "Ctrl+Enter",
  focusSearch: "Ctrl+F",
  toggleTheme: "Ctrl+Shift+L",
  toggleMode: "Ctrl+Shift+M",
  toggleLanguage: "Ctrl+Shift+Y",
  tabChanges: "Ctrl+1",
  tabHistory: "Ctrl+2",
  tabBranches: "Ctrl+3",
  palette: "Ctrl+K",
  fetch: "Ctrl+Shift+F",
  pull: "Ctrl+Shift+P",
  push: "Ctrl+P",
  goHome: "Ctrl+Shift+H",
  aiChat: "Ctrl+L",
  nextTab: "Ctrl+Tab",
  prevTab: "Ctrl+Shift+Tab",
  closeTab: "Ctrl+W",
  closeOverlay: "Escape",
};

export const actionOrder = Object.keys(defaultShortcuts) as ActionId[];

const KEY = "grafit.shortcuts.v1";

/** Turns a keyboard event into a stable combo string like "Ctrl+Shift+K". */
export function comboFromEvent(e: KeyboardEvent): string | null {
  const ignored = ["Control", "Shift", "Alt", "Meta", "AltGraph", "CapsLock"];
  if (ignored.includes(e.key)) return null;
  // `code` keeps shortcuts layout-independent (Russian layout types different letters).
  let key: string;
  if (e.code.startsWith("Key")) key = e.code.slice(3);
  else if (e.code.startsWith("Digit")) key = e.code.slice(5);
  else if (e.code === "Comma") key = ",";
  else if (e.code === "Period") key = ".";
  else if (e.code === "Slash") key = "/";
  else if (e.code === "Backquote") key = "`";
  else if (e.code === "Space") key = "Space";
  else key = e.key.length === 1 ? e.key.toUpperCase() : e.key;
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  parts.push(key);
  return parts.join("+");
}

class Shortcuts {
  map = $state<Record<ActionId, string>>({ ...defaultShortcuts });
  /** While true, the global handler ignores keys so a new combo can be recorded. */
  recording = $state(false);
  #handlers = new Map<ActionId, Set<() => void>>();

  init() {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Record<ActionId, string>>;
      this.map = { ...defaultShortcuts, ...saved };
    } catch {
      this.map = { ...defaultShortcuts };
    }
  }

  set(action: ActionId, combo: string) {
    // A combo belongs to one action only: the previous owner loses it.
    for (const id of actionOrder) if (id !== action && this.map[id] === combo) this.map[id] = "";
    this.map[action] = combo;
    this.save();
  }

  clear(action: ActionId) {
    this.map[action] = "";
    this.save();
  }

  reset() {
    this.map = { ...defaultShortcuts };
    this.save();
  }

  conflictFor(action: ActionId, combo: string): ActionId | null {
    return actionOrder.find((id) => id !== action && this.map[id] === combo) ?? null;
  }

  on(action: ActionId, fn: () => void): () => void {
    if (!this.#handlers.has(action)) this.#handlers.set(action, new Set());
    this.#handlers.get(action)!.add(fn);
    return () => this.#handlers.get(action)?.delete(fn);
  }

  /** Runs an action as if its shortcut was pressed (command palette). */
  trigger(action: ActionId): boolean {
    const fns = this.#handlers.get(action);
    if (!fns || fns.size === 0) return false;
    for (const fn of [...fns]) fn();
    return true;
  }

  /** Returns true when the event triggered an action. */
  handle(e: KeyboardEvent): boolean {
    if (this.recording) return false;
    const combo = comboFromEvent(e);
    if (!combo) return false;
    const action = actionOrder.find((id) => this.map[id] === combo);
    if (!action) return false;
    const fns = this.#handlers.get(action);
    if (!fns || fns.size === 0) return false;
    e.preventDefault();
    for (const fn of [...fns]) fn();
    return true;
  }

  private save() {
    try {
      localStorage.setItem(KEY, JSON.stringify(this.map));
    } catch {
      /* ignore */
    }
  }
}

export const shortcuts = new Shortcuts();
