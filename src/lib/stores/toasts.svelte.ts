import { settings } from "$lib/stores/settings.svelte";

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

  push(t: Omit<Toast, "id">, sound = true) {
    const id = this.#next++;
    this.list = [...this.list.slice(-3), { ...t, id }];
    if (sound) playSound(t.kind);
    const seconds = t.kind === "error" ? Math.max(settings.toastSeconds, 9) : settings.toastSeconds;
    window.setTimeout(() => this.dismiss(id), seconds * 1000);
    return id;
  }

  ok(title: string, text?: string, action?: Toast["action"]) {
    return this.push({ kind: "ok", title, text, action });
  }

  error(title: string, err: unknown) {
    return this.push({ kind: "error", title, text: String(err) });
  }

  info(title: string, text?: string) {
    return this.push({ kind: "info", title, text });
  }

  dismiss(id: number) {
    this.list = this.list.filter((t) => t.id !== id);
  }
}

export const toasts = new Toasts();
