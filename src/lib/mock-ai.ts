/** The AI part of the demo backend: providers, keys kept in memory and a streamed sample answer. */
import type { AiChatRequest, AiEvent, AiModel, AiPreset, Diff, MergeFiles, ToolRequest } from "./api";

const presets: AiPreset[] = [
  { id: "openai", label: "OpenAI", wire: "openai", baseUrl: "https://api.openai.com/v1", customUrl: false, needsKey: true, keyUrl: "https://platform.openai.com/api-keys" },
  { id: "anthropic", label: "Anthropic", wire: "anthropic", baseUrl: "https://api.anthropic.com/v1", customUrl: false, needsKey: true, keyUrl: "https://console.anthropic.com/settings/keys" },
  { id: "gemini", label: "Google Gemini", wire: "openai", baseUrl: "https://generativelanguage.googleapis.com/v1beta/openai", customUrl: false, needsKey: true, keyUrl: "https://aistudio.google.com/apikey" },
  { id: "openrouter", label: "OpenRouter", wire: "openai", baseUrl: "https://openrouter.ai/api/v1", customUrl: false, needsKey: true, keyUrl: "https://openrouter.ai/keys" },
  { id: "mistral", label: "Mistral", wire: "openai", baseUrl: "https://api.mistral.ai/v1", customUrl: false, needsKey: true, keyUrl: "https://console.mistral.ai/api-keys" },
  { id: "groq", label: "Groq", wire: "openai", baseUrl: "https://api.groq.com/openai/v1", customUrl: false, needsKey: true, keyUrl: "https://console.groq.com/keys" },
  { id: "deepseek", label: "DeepSeek", wire: "openai", baseUrl: "https://api.deepseek.com/v1", customUrl: false, needsKey: true, keyUrl: "https://platform.deepseek.com/api_keys" },
  { id: "xai", label: "xAI", wire: "openai", baseUrl: "https://api.x.ai/v1", customUrl: false, needsKey: true, keyUrl: "https://console.x.ai" },
  { id: "ollama", label: "Ollama", wire: "openai", baseUrl: "http://localhost:11434/v1", customUrl: true, needsKey: false, keyUrl: null },
  { id: "lmstudio", label: "LM Studio", wire: "openai", baseUrl: "http://localhost:1234/v1", customUrl: true, needsKey: false, keyUrl: null },
  { id: "compatible", label: "OpenAI-compatible", wire: "openai", baseUrl: "", customUrl: true, needsKey: false, keyUrl: null },
];

const models: Record<string, string[]> = {
  openai: ["demo-gpt-large", "demo-gpt-mini", "demo-reasoner"],
  anthropic: ["demo-claude-large", "demo-claude-fast"],
  gemini: ["demo-gemini-pro", "demo-gemini-flash"],
  openrouter: ["vendor-a/large", "vendor-b/medium", "vendor-c/small", "vendor-d/coder"],
  ollama: ["llama-demo:8b", "qwen-demo:14b"],
};

const keys = new Map<string, string>();
const running = new Map<string, () => void>();
const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

function answer(req: AiChatRequest): string {
  const q = req.messages.at(-1)?.content.toLowerCase() ?? "";
  const branch = /Branch: (\S+)/.exec(req.system ?? "")?.[1] ?? "main";
  if (q.includes("commit") || q.includes("коммит")) {
    return [
      "Here is a message for the staged changes:",
      "",
      "```",
      "feat(payments): retry failed card charges",
      "",
      "Retries a declined charge up to three times with backoff",
      "and logs each attempt.",
      "```",
      "",
      `It follows Conventional Commits. You are on **${branch}**, so push when ready.`,
    ].join("\n");
  }
  return [
    `This is the demo assistant, answering on **${branch}** with \`${req.model}\`.`,
    "",
    "In the desktop app this panel talks to the provider chosen in **Settings → AI**. It can:",
    "",
    "- explain a diff or a commit",
    "- write a commit message for what is staged",
    "- help resolve a merge conflict",
    "",
    "```bash",
    "git rebase --continue",
    "```",
  ].join("\n");
}

export const aiMock = {
  aiPresets: async (): Promise<AiPreset[]> => presets,
  aiKeyStatus: async (provider: string): Promise<boolean> => keys.has(provider),
  aiKeySet: async (provider: string, key: string | null): Promise<void> => {
    if (key?.trim()) keys.set(provider, key.trim());
    else keys.delete(provider);
  },
  aiModels: async (provider: string, baseUrl?: string): Promise<AiModel[]> => {
    await wait(250);
    const p = presets.find((x) => x.id === provider);
    if (p?.needsKey && !keys.has(provider)) throw new Error(`Paste your ${p.label} key in Settings → AI.`);
    if (provider === "compatible" && !baseUrl?.trim()) throw new Error("Enter the server address, for example http://localhost:8080/v1.");
    return (models[provider] ?? ["demo-model"]).map((id) => ({ id, name: id, context: 128_000 }));
  },
  aiChat: async (id: string, req: AiChatRequest, onEvent: (e: AiEvent) => void): Promise<void> => {
    let stopped = false;
    running.set(id, () => (stopped = true));
    try {
      await wait(200);
      const words = answer(req).split(/(?<=\s)/);
      for (const w of words) {
        if (stopped) return onEvent({ type: "done", stopped: true, inputTokens: null, outputTokens: null });
        onEvent({ type: "text", text: w });
        await wait(18);
      }
      onEvent({ type: "done", stopped: false, inputTokens: 420, outputTokens: words.length });
    } finally {
      running.delete(id);
    }
  },
  aiCancel: async (id: string): Promise<void> => running.get(id)?.(),
};

/**
 * The difftool and mergetool window in the demo: `localStorage["grafit.demo.tool"]` set to
 * "diff" or "merge" shows it with sample files.
 */
const toolMode = (() => {
  try {
    return localStorage.getItem("grafit.demo.tool");
  } catch {
    return null;
  }
})();
let toolSetup = { difftool: false, mergetool: false };

export const toolMock = {
  toolRequest: async (): Promise<ToolRequest | null> =>
    toolMode === "diff"
      ? { kind: "diff", local: "/tmp/git-blob-a1/server.ts", remote: "/home/dev/shop-api/src/server.ts" }
      : toolMode === "merge"
        ? { kind: "merge", base: "/tmp/server_BASE.ts", local: "/tmp/server_LOCAL.ts", remote: "/tmp/server_REMOTE.ts", merged: "/home/dev/shop-api/src/server.ts" }
        : null,
  toolDiff: async (): Promise<Diff> => ({
    binary: false,
    truncated: false,
    text: [
      "diff --git a/server.ts b/server.ts",
      "--- a/server.ts",
      "+++ b/server.ts",
      "@@ -1,6 +1,7 @@",
      ' import express from "express";',
      '-import { logger } from "./log";',
      '+import { logger } from "./lib/log";',
      '+import { retry } from "./lib/retry";',
      " ",
      " const app = express();",
      "-const port = 3000;",
      "+const port = Number(process.env.PORT ?? 3000);",
      " app.listen(port);",
      "",
    ].join("\n"),
  }),
  toolMergeFiles: async (): Promise<MergeFiles> => ({
    name: "server.ts",
    base: 'const port = 3000;\n',
    local: "const port = 8080;\n",
    remote: "const port = Number(process.env.PORT);\n",
    merged: [
      'import express from "express";',
      "<<<<<<< HEAD",
      "const port = 8080;",
      "||||||| base",
      "const port = 3000;",
      "=======",
      "const port = Number(process.env.PORT);",
      ">>>>>>> feature/env-port",
      "app.listen(port);",
      "",
    ].join("\n"),
  }),
  toolMergeSave: async (text: string): Promise<void> => {
    (globalThis as { __toolSaved?: string }).__toolSaved = text;
  },
  toolClose: async (): Promise<void> => {
    (globalThis as { __toolClosed?: boolean }).__toolClosed = true;
  },
  toolSetup: async (enable: boolean) => (toolSetup = { difftool: enable, mergetool: enable }),
  toolSetupStatus: async () => toolSetup,
};
