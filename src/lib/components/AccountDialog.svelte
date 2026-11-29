<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type DeviceCode, type Provider } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { accounts, tokenUrl } from "$lib/stores/accounts.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "./Icon.svelte";

  const t = $derived(i18n.t.hub);

  type Tab = "browser" | "token";
  let tab = $state<Tab>("browser");

  // Browser sign-in (OAuth device flow)
  let ghHost = $state("github.com");
  let builtinId = $state<string | null>(null);
  let clientId = $state(settings.githubClientId);
  let device = $state<DeviceCode | null>(null);
  let waiting = $state(false);
  let copied = $state(false);
  let timer: number | undefined;
  let cancelled = false;

  // Token sign-in
  let provider = $state<Provider>("github");
  let host = $state("github.com");
  let token = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);

  const effectiveId = $derived(clientId.trim() || builtinId || "");

  // github.com: the regular sign-in page in the system browser (like VS Code).
  // GitHub Enterprise: device code with the company's own OAuth app.
  let webReady = $state(false);
  let webWaiting = $state(false);
  let enterprise = $state(false);

  onMount(() => {
    api.githubClientId().then((id) => (builtinId = id)).catch(() => {});
    api.githubWebAvailable().then((v) => (webReady = v)).catch(() => {});
    return () => {
      stop();
      if (webWaiting) api.githubWebCancel().catch(() => {});
    };
  });

  async function signInWeb() {
    error = null;
    webWaiting = true;
    try {
      const a = await api.githubWebSignin();
      await accounts.load();
      toasts.ok(t.signedIn, `${a.login} · ${a.host}`);
      webWaiting = false;
      close();
    } catch (e) {
      webWaiting = false;
      error = String(e);
    }
  }

  function cancelWeb() {
    api.githubWebCancel().catch(() => {});
    webWaiting = false;
  }

  function stop() {
    cancelled = true;
    window.clearTimeout(timer);
  }

  function close() {
    stop();
    accounts.closeDialog();
  }

  function setProvider(p: Provider) {
    provider = p;
    const hosts: Record<Provider, string> = { github: "github.com", gitlab: "gitlab.com", gitea: "codeberg.org", bitbucket: "", azure: "dev.azure.com" };
    host = hosts[p];
  }

  async function startBrowser() {
    error = null;
    cancelled = false;
    if (clientId.trim() !== settings.githubClientId) settings.update("githubClientId", clientId.trim());
    try {
      device = await api.githubDeviceStart(ghHost, effectiveId || undefined);
      waiting = true;
      await navigator.clipboard?.writeText(device.userCode).then(() => (copied = true)).catch(() => {});
      await openExternal(device.verificationUri);
      poll(device.interval);
    } catch (e) {
      error = String(e);
      device = null;
    }
  }

  function poll(interval: number) {
    timer = window.setTimeout(async () => {
      if (cancelled || !device) return;
      try {
        const r = await api.githubDevicePoll(ghHost, device.deviceCode, effectiveId || undefined);
        if (r.state === "done") {
          waiting = false;
          await accounts.load();
          toasts.ok(t.signedIn, `${r.account.login} · ${r.account.host}`);
          close();
          return;
        }
        poll(r.slowDown ? interval + 5 : interval);
      } catch (e) {
        waiting = false;
        device = null;
        error = String(e);
      }
    }, interval * 1000);
  }

  async function addToken(e: Event) {
    e.preventDefault();
    busy = true;
    error = null;
    try {
      const a = await accounts.addToken(provider, host, token);
      toasts.ok(t.signedIn, `${a.login} · ${a.host}`);
      close();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "Escape") close();
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && close()} role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="acc-title" transition:scale={{ start: 0.97, duration: 160 }}>
    <div class="head">
      <h2 id="acc-title">{t.addAccount}</h2>
      <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={close}><Icon name="close" size={13} /></button>
    </div>

    <div class="tabs" role="tablist">
      <button role="tab" aria-selected={tab === "browser"} class:on={tab === "browser"} onclick={() => ((tab = "browser"), (error = null))}>
        <Icon name="globe" size={14} />{t.viaBrowser}
      </button>
      <button role="tab" aria-selected={tab === "token"} class:on={tab === "token"} onclick={() => ((tab = "token"), (error = null))}>
        <Icon name="key" size={14} />{t.viaToken}
      </button>
    </div>

    {#if tab === "browser" && !enterprise}
      <div class="web">
        <div class="gh-mark" aria-hidden="true">
          <svg viewBox="0 0 16 16" width="34" height="34" fill="currentColor"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/></svg>
        </div>
        {#if webWaiting}
          <p class="wait"><span class="spinner"></span>{t.webWaiting}</p>
          <p class="muted center">{t.webWaitingHint}</p>
          <div class="row"><button class="btn small" onclick={cancelWeb}>{i18n.t.common.cancel}</button></div>
        {:else}
          <p class="muted center">{t.webHint}</p>
          <button class="btn primary big" onclick={signInWeb} disabled={!webReady}>{t.signInGithub}</button>
          {#if !webReady}<p class="muted center small-note">{t.webNotReady}</p>{/if}
        {/if}
        <button class="link" onclick={() => ((enterprise = true), (ghHost = ""))}>{t.useEnterprise}</button>
      </div>
    {:else if tab === "browser"}
      {#if device}
        <div class="device">
          <p class="muted">{t.deviceStep}</p>
          <div class="code mono">{device.userCode}</div>
          <div class="row">
            <button class="btn small" onclick={() => navigator.clipboard?.writeText(device!.userCode).then(() => (copied = true))}>
              <Icon name="copy" size={13} />{copied ? t.copied : t.copyCode}
            </button>
            <button class="btn small" onclick={() => openExternal(device!.verificationUri)}>
              <Icon name="external" size={13} />{t.openPage}
            </button>
          </div>
          {#if waiting}<p class="wait"><span class="spinner"></span>{t.waitingApproval}</p>{/if}
        </div>
      {:else}
        <p class="muted">{t.browserHint}</p>
        <label class="field">
          {t.server}
          <input bind:value={ghHost} placeholder="github.company.com" />
        </label>
        {#if !builtinId || ghHost !== "github.com"}
          <label class="field">
            {t.clientId}
            <input class="mono" bind:value={clientId} placeholder="Iv1.0123456789abcdef" />
            <span class="hint">
              {t.clientIdHint}
              <button class="link" onclick={() => openExternal(`https://${ghHost || "github.com"}/settings/applications/new`)}>{t.registerApp}</button>
            </span>
          </label>
        {/if}
        <div class="dialog-actions">
          <button class="btn" onclick={() => (enterprise = false)}>{i18n.t.settings.back}</button>
          <button class="btn primary" onclick={startBrowser} disabled={!effectiveId || !ghHost.trim()}>
            <Icon name="globe" size={14} />{t.signInGithub}
          </button>
        </div>
      {/if}
    {:else}
      <form class="form" onsubmit={addToken}>
        <div class="providers" role="radiogroup" aria-label={t.provider}>
          {#each [["github", "GitHub"], ["gitlab", "GitLab"], ["gitea", "Gitea / Forgejo"], ["bitbucket", "Bitbucket DC"], ["azure", "Azure DevOps"]] as [id, label] (id)}
            <button type="button" role="radio" aria-checked={provider === id} class:on={provider === id} onclick={() => setProvider(id as Provider)}>{label}</button>
          {/each}
        </div>
        <label class="field">
          {t.server}
          <input bind:value={host} placeholder={provider === "bitbucket" ? "bitbucket.company.com" : provider === "azure" ? "tfs.company.com" : "github.com"} />
          <span class="hint">{t.serverHint}</span>
        </label>
        <label class="field">
          {t.token}
          <input class="mono" type="password" bind:value={token} autocomplete="off" spellcheck="false" />
          <span class="hint">
            {t.tokenHint}
            <button type="button" class="link" onclick={() => openExternal(tokenUrl(provider, host))}>{t.createToken}</button>
          </span>
        </label>
        <div class="dialog-actions">
          <button type="button" class="btn" onclick={close}>{i18n.t.common.cancel}</button>
          <button class="btn primary" disabled={busy || !token.trim() || !host.trim()}>
            {#if busy}<span class="spinner"></span>{/if}{t.signIn}
          </button>
        </div>
      </form>
    {/if}

    {#if error}<div class="error-box">{error}</div>{/if}
    <p class="secure"><Icon name="lock" size={12} />{t.secureNote}</p>
  </div>
</div>

<style>
  .web {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 6px 0 2px;
  }

  .gh-mark {
    width: 60px;
    height: 60px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--text);
    color: var(--bg);
  }

  .center {
    text-align: center;
    max-width: 380px;
  }

  .big {
    height: 42px;
    padding: 0 22px;
    font-size: 14px;
  }

  .small-note {
    font-size: 12px;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .tabs,
  .providers {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 3px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .tabs button,
  .providers button {
    flex: 1 1 auto;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 32px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    font-weight: 500;
  }

  .tabs button.on,
  .providers button.on {
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.15);
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .hint {
    color: var(--text-faint);
    font-size: 11.5px;
  }

  .link {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font-size: inherit;
  }

  .link:hover {
    text-decoration: underline;
  }

  .device {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
    text-align: center;
  }

  .code {
    padding: 12px 22px;
    font-size: 28px;
    font-weight: 700;
    letter-spacing: 0.12em;
    border-radius: var(--radius-lg);
    background: var(--accent-soft);
    color: var(--text);
    user-select: all;
  }

  .row {
    display: flex;
    gap: 8px;
  }

  .wait {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    color: var(--text-muted);
  }

  .secure {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0;
    font-size: 11.5px;
    color: var(--text-faint);
  }
</style>
