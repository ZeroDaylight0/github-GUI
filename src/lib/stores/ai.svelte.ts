import { api, type AiEvent, type AiMessage, type AiModel, type AiPreset } from "$lib/api";

interface Persisted {
  provider: string;
  /** Chosen model per provider, so switching back keeps it. */
  models: Record<string, string>;
  /** Address per provider that allows one (Ollama, LM Studio, compatible servers). */
  baseUrls: Record<string, string>;
  shareContext: boolean;
  panelOpen: boolean;
  panelWidth: number;
}

interface CachedModels {
  at: number;
  list: AiModel[];
}

export interface ChatItem {
  id: string;
  role: "user" | "assistant";
  content: string;
  reasoning?: string;
  error?: string;
  streaming?: boolean;
  stopped?: boolean;
  tokens?: { input: number | null; output: number | null };
}

const KEY = "grafit.ai.v1";
const MODELS_KEY = "grafit.ai.models.v1";
/** Model lists change rarely; refresh them in the background after this long. */
export const MODELS_TTL = 30 * 60_000;
const MIN_WIDTH = 300;
const MAX_WIDTH = 720;

function read<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? { ...fallback, ...(JSON.parse(raw) as T) } : fallback;
  } catch {
    return fallback;
  }
}

function write(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    /* storage full or blocked: the settings still apply for this session */
  }
}

const uid = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36);

class Ai {
  presets = $state.raw<AiPreset[]>([]);
  provider = $state("openai");
  #models = $state<Record<string, string>>({});
  #baseUrls = $state<Record<string, string>>({});
  shareContext = $state(true);
  panelOpen = $state(false);
  panelWidth = $state(380);

  hasKey = $state(false);
  models = $state.raw<AiModel[]>([]);
  modelsAt = $state(0);
  modelsLoading = $state(false);
  modelsError = $state<string | null>(null);

  chat = $state<ChatItem[]>([]);
  #running: string | null = null;
  #started = false;
  #timer: ReturnType<typeof setInterval> | null = null;

  get preset(): AiPreset | undefined {
    return this.presets.find((p) => p.id === this.provider);
  }

  get model(): string {
    return this.#models[this.provider] ?? "";
  }

  get baseUrl(): string {
    const p = this.preset;
    if (!p) return "";
    return p.customUrl ? (this.#baseUrls[p.id] ?? p.baseUrl) : p.baseUrl;
  }

  /** Everything needed to send a message is in place. */
  get ready(): boolean {
    const p = this.preset;
    return !!p && (!p.needsKey || this.hasKey) && !!this.model && !!this.baseUrl;
  }

  get busy(): boolean {
    return this.chat.some((m) => m.streaming);
  }

  async init() {
    if (this.#started) return;
    this.#started = true;
    const saved = read<Persisted>(KEY, {
      provider: "openai",
      models: {},
      baseUrls: {},
      shareContext: true,
      panelOpen: false,
      panelWidth: 380,
    });
    this.provider = saved.provider;
    this.#models = saved.models;
    this.#baseUrls = saved.baseUrls;
    this.shareContext = saved.shareContext;
    this.panelOpen = saved.panelOpen;
    this.panelWidth = Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, saved.panelWidth));
    try {
      this.presets = await api.aiPresets();
    } catch {
      this.presets = [];
    }
    if (!this.preset && this.presets.length) this.provider = this.presets[0].id;
    await this.#loadProvider();
    // Keep the list fresh while the app runs; a cached list shows instantly meanwhile.
    this.#timer ??= setInterval(() => void this.refreshModels(), MODELS_TTL);
  }

  #save() {
    write(KEY, {
      provider: this.provider,
      models: this.#models,
      baseUrls: this.#baseUrls,
      shareContext: this.shareContext,
      panelOpen: this.panelOpen,
      panelWidth: this.panelWidth,
    } satisfies Persisted);
  }

  #cacheKey() {
    return `${this.provider} ${this.baseUrl}`;
  }

  async #loadProvider() {
    this.modelsError = null;
    const cache = read<Record<string, CachedModels>>(MODELS_KEY, {})[this.#cacheKey()];
    this.models = cache?.list ?? [];
    this.modelsAt = cache?.at ?? 0;
    try {
      this.hasKey = await api.aiKeyStatus(this.provider);
    } catch {
      this.hasKey = false;
    }
    await this.refreshModels();
  }

  async setProvider(id: string) {
    if (id === this.provider) return;
    this.provider = id;
    this.#save();
    await this.#loadProvider();
  }

  setModel(id: string) {
    this.#models = { ...this.#models, [this.provider]: id.trim() };
    this.#save();
  }

  async setBaseUrl(url: string) {
    this.#baseUrls = { ...this.#baseUrls, [this.provider]: url.trim() };
    this.#save();
    await this.#loadProvider();
  }

  async saveKey(key: string | null) {
    await api.aiKeySet(this.provider, key);
    this.hasKey = !!key?.trim();
    await this.refreshModels(true);
  }

  setShareContext(on: boolean) {
    this.shareContext = on;
    this.#save();
  }

  /** Fetches the provider's models unless a fresh list is cached. */
  async refreshModels(force = false) {
    const p = this.preset;
    if (!p || (p.needsKey && !this.hasKey) || !this.baseUrl) {
      this.modelsLoading = false;
      return;
    }
    if (!force && this.models.length && Date.now() - this.modelsAt < MODELS_TTL) return;
    const key = this.#cacheKey();
    this.modelsLoading = true;
    this.modelsError = null;
    try {
      const list = await api.aiModels(p.id, p.customUrl ? this.baseUrl : undefined);
      if (key !== this.#cacheKey()) return;
      this.models = list;
      this.modelsAt = Date.now();
      const all = read<Record<string, CachedModels>>(MODELS_KEY, {});
      all[key] = { at: this.modelsAt, list };
      write(MODELS_KEY, all);
      // A model that disappeared from the list falls back to the newest one.
      if (list.length && !list.some((m) => m.id === this.model)) this.setModel(list[0].id);
    } catch (e) {
      if (key === this.#cacheKey()) this.modelsError = e instanceof Error ? e.message : String(e);
    } finally {
      if (key === this.#cacheKey()) this.modelsLoading = false;
    }
  }

  togglePanel(open = !this.panelOpen) {
    this.panelOpen = open;
    this.#save();
  }

  setPanelWidth(px: number) {
    this.panelWidth = Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, px)));
  }

  commitPanelWidth() {
    this.#save();
  }

  /** Sends a message and streams the answer into the chat. */
  async send(text: string, system?: string) {
    const content = text.trim();
    if (!content || this.busy) return;
    this.chat.push({ id: uid(), role: "user", content });
    await this.#answer(system);
  }

  /** Asks again for the last answer, replacing it. */
  async retry(system?: string) {
    if (this.busy) return;
    if (this.chat.at(-1)?.role === "assistant") this.chat.pop();
    if (this.chat.at(-1)?.role === "user") await this.#answer(system);
  }

  async #answer(system?: string) {
    const history: AiMessage[] = this.chat
      .filter((m) => !m.error && m.content)
      .map((m) => ({ role: m.role, content: m.content }));
    const id = uid();
    this.chat.push({ id, role: "assistant", content: "", streaming: true });
    // Reading the item back from the array gives the reactive proxy, so updates render.
    const item = this.chat[this.chat.length - 1];
    this.#running = id;
    const onEvent = (e: AiEvent) => {
      if (e.type === "text") item.content += e.text;
      else if (e.type === "reasoning") item.reasoning = (item.reasoning ?? "") + e.text;
      else if (e.type === "error") {
        item.error = e.message;
        item.streaming = false;
      } else {
        item.streaming = false;
        item.stopped = e.stopped;
        item.tokens = { input: e.inputTokens, output: e.outputTokens };
      }
    };
    try {
      await api.aiChat(
        id,
        { provider: this.provider, baseUrl: this.preset?.customUrl ? this.baseUrl : undefined, model: this.model, system, messages: history },
        onEvent,
      );
    } catch (e) {
      item.error = e instanceof Error ? e.message : String(e);
    } finally {
      item.streaming = false;
      if (this.#running === id) this.#running = null;
    }
  }

  stop() {
    if (this.#running) void api.aiCancel(this.#running);
  }

  clear() {
    this.stop();
    this.chat = [];
  }
}

export const ai = new Ai();
