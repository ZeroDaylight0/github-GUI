import { settings } from "$lib/stores/settings.svelte";
import { localizeGitError } from "$lib/gitHints";

export type ToastKind = "ok" | "error" | "info";

export interface Toast {
  id: number;
  kind: ToastKind;
  title: string;
  text?: string;
  action?: { label: string; run: () => void };
}

const SOUND_KEY = "grafit.sound.v1";

let audio: AudioContext | null = null;

/** Short synthesized tones: no sound files to ship, no decoding cost. */
function tone(kind: ToastKind, style: "soft" | "chime", volume: number) {
  audio ??= new AudioContext();
  const ctx = audio;
  const notes = kind === "error" ? [330, 247] : style === "chime" ? [784, 1047] : [660];
  notes.forEach((freq, i) => {
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    const start = ctx.currentTime + i * 0.09;
    osc.type = "sine";
    osc.frequency.value = freq;
    gain.gain.setValueAtTime(0, start);
    gain.gain.linearRampToValueAtTime(volume * 0.25, start + 0.012);
    gain.gain.exponentialRampToValueAtTime(0.0001, start + 0.32);
    osc.connect(gain).connect(ctx.destination);
    osc.start(start);
    osc.stop(start + 0.34);
  });
}

export function customSound(): string | null {
  try {
    return localStorage.getItem(SOUND_KEY);
  } catch {
    return null;
  }
}

export function setCustomSound(dataUrl: string | null) {
  try {
    if (dataUrl) localStorage.setItem(SOUND_KEY, dataUrl);
    else localStorage.removeItem(SOUND_KEY);
  } catch {
    /* too large: keep the previous sound */
  }
}

export function playSound(kind: ToastKind) {
  const mode = settings.notifySound;
  if (mode === "off") return;
  try {
    if (mode === "custom") {
      const src = customSound();
      if (src) {
        const a = new Audio(src);
        a.volume = settings.notifyVolume;
        void a.play();
        return;
      }
    }
    tone(kind, mode === "chime" ? "chime" : "soft", settings.notifyVolume);
  } catch {
    /* audio can be blocked; notifications still show */
  }
}

class Toasts {
  list = $state<Toast[]>([]);
  #next = 1;
  /** Auto-dismiss timers; paused while the pointer or focus is on a notification. */
  #timers = new Map<number, { handle?: number; left: number; started: number }>();

  push(t: Omit<Toast, "id">, sound = true) {
    const id = this.#next++;
    const kept = this.list.slice(-3);
    for (const old of this.list) if (!kept.includes(old)) this.#clear(old.id);
    this.list = [...kept, { ...t, id }];
    if (sound) playSound(t.kind);
    const seconds = t.kind === "error" ? Math.max(settings.toastSeconds, 9) : settings.toastSeconds;
    this.#timers.set(id, { left: seconds * 1000, started: 0 });
    this.resume(id);
    return id;
  }

  ok(title: string, text?: string, action?: Toast["action"]) {
    return this.push({ kind: "ok", title, text, action });
  }

  error(title: string, err: unknown) {
    return this.push({ kind: "error", title, text: errorText(err) });
  }

  info(title: string, text?: string) {
    return this.push({ kind: "info", title, text });
  }

  /** Stops the countdown, so a long error does not vanish while it is being read. */
  pause(id: number) {
    const t = this.#timers.get(id);
    if (!t || t.handle === undefined) return;
    window.clearTimeout(t.handle);
    t.handle = undefined;
    t.left = Math.max(1500, t.left - (Date.now() - t.started));
  }

  resume(id: number) {
    const t = this.#timers.get(id);
    if (!t || t.handle !== undefined) return;
    t.started = Date.now();
    t.handle = window.setTimeout(() => this.dismiss(id), t.left);
  }

  dismiss(id: number) {
    this.#clear(id);
    this.list = this.list.filter((t) => t.id !== id);
  }

  #clear(id: number) {
    const t = this.#timers.get(id);
    if (t?.handle !== undefined) window.clearTimeout(t.handle);
    this.#timers.delete(id);
  }
}

/** Readable text for anything thrown: Error objects lose the "Error: " prefix. */
function errorText(err: unknown): string {
  let text: string;
  if (err instanceof Error) text = err.message;
  else if (typeof err === "string") text = err;
  else if (err && typeof err === "object" && "message" in err) text = String((err as { message: unknown }).message);
  else text = String(err);
  return localizeGitError(text);
}

export const toasts = new Toasts();
