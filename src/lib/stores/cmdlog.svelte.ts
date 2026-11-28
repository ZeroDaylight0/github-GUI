import { listen } from "@tauri-apps/api/event";
import { api, isTauri, type CommandEntry } from "$lib/api";

const KEEP = 300;

class CommandLog {
  entries = $state<CommandEntry[]>([]);
  #started = false;

  async init() {
    if (this.#started) return;
    this.#started = true;
    this.entries = await api.gitCommandLog().catch(() => []);
    if (isTauri) {
      listen<CommandEntry>("git-command", (e) => {
        const next = [...this.entries, e.payload];
        this.entries = next.length > KEEP ? next.slice(next.length - KEEP) : next;
      });
    }
  }

  clear() {
    this.entries = [];
  }
}

export const cmdlog = new CommandLog();
