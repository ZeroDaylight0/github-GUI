import { api, isTauri } from "$lib/api";
import { settings } from "$lib/stores/settings.svelte";
import { toasts } from "$lib/stores/toasts.svelte";
import { cmdlog } from "$lib/stores/cmdlog.svelte";
import { accounts } from "$lib/stores/accounts.svelte";
import { i18n, fmt } from "$lib/i18n/index.svelte";
import { openExternal } from "$lib/folders";

const REPO = "ZeroDaylight0/github-GUI";

/** Sends proxy, certificate and offline settings to the backend (git and API calls). */
export async function applyNetwork(): Promise<string | null> {
  try {
    await api.netConfigure({ proxy: settings.proxy || undefined, proxyAuth: settings.proxyAuth || undefined, caFile: settings.caFile || undefined, offline: settings.offline });
    return null;
  } catch (e) {
    return String(e);
  }
}

function newer(latest: string, current: string): boolean {
  const a = latest.replace(/^v/, "").split(".").map(Number);
  const b = current.replace(/^v/, "").split(".").map(Number);
  for (let i = 0; i < 3; i++) {
    if ((a[i] ?? 0) > (b[i] ?? 0)) return true;
    if ((a[i] ?? 0) < (b[i] ?? 0)) return false;
  }
  return false;
}

/** Looks at the latest GitHub release; only a version number is requested, nothing is sent. */
export async function checkForUpdate(manual: boolean) {
  const t = i18n.t.hub;
  if (settings.offline) {
    if (manual) toasts.info(t.offlineOn);
    return;
  }
  try {
    const r = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!r.ok) throw new Error(`HTTP ${r.status}`);
    const rel = (await r.json()) as { tag_name: string; html_url: string };
    if (newer(rel.tag_name, __APP_VERSION__)) {
      toasts.ok(fmt(t.updateAvailable, { v: rel.tag_name }), t.updateHint, { label: t.download, run: () => openExternal(rel.html_url) });
    } else if (manual) {
      toasts.ok(fmt(t.upToDate, { v: __APP_VERSION__ }));
    }
  } catch (e) {
    if (manual) toasts.error(t.updateFailed, e);
  }
}

/** A report for bug reports: versions and settings, without tokens, paths, names or file contents. */
export async function exportDiagnostics() {
  const t = i18n.t.hub;
  const git = await api.gitInfo().catch(() => null);
  const { backgroundImage: _img, ...appearance } = settings.appearance;
  const report = {
    app: "Grafit",
    version: __APP_VERSION__,
    createdAt: new Date().toISOString(),
    platform: navigator.userAgent,
    language: i18n.locale,
    git: git ? { version: git.version, source: git.source } : null,
    settings: {
      theme: settings.theme,
      mode: settings.mode,
      autoRefresh: settings.autoRefresh,
      pullMode: settings.pullMode,
      fetchOnOpen: settings.fetchOnOpen,
      proxy: settings.proxy ? "set" : "none",
      customCertificate: !!settings.caFile,
      offline: settings.offline,
      lockedByPolicy: settings.locked,
      appearance,
    },
    accounts: accounts.list.map((a) => ({ provider: a.provider, host: a.host === "github.com" || a.host === "gitlab.com" ? a.host : "self-hosted" })),
    // Only the git sub-command and timing: arguments can contain branch names or paths.
    recentCommands: cmdlog.entries.slice(-80).map((e) => ({ command: e.command.split(" ").slice(0, 2).join(" "), ms: e.millis, ok: e.ok })),
  };
  const text = JSON.stringify(report, null, 2);
  const name = `grafit-diagnostics-${new Date().toISOString().slice(0, 10)}.json`;
  if (isTauri) {
    const { save } = await import("@tauri-apps/plugin-dialog");
    const path = await save({ defaultPath: name, filters: [{ name: "JSON", extensions: ["json"] }] });
    if (!path) return;
    await api.saveText(path, text);
    toasts.ok(t.diagSaved, path);
  } else {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([text], { type: "application/json" }));
    a.download = name;
    a.click();
    toasts.ok(t.diagSaved, name);
  }
}
