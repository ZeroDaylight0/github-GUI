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

  onMount(() => {
    api.githubClientId().then((id) => (builtinId = id)).catch(() => {});
    return stop;
  });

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
    host = p === "github" ? "github.com" : p === "gitlab" ? "gitlab.com" : "codeberg.org";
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

    {#if tab === "browser"}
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
          <input bind:value={ghHost} placeholder="github.com" />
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
          <button class="btn primary" onclick={startBrowser} disabled={!effectiveId || !ghHost.trim()}>
            <Icon name="globe" size={14} />{t.signInGithub}
          </button>
        </div>
      {/if}
    {:else}
      <form class="form" onsubmit={addToken}>
        <div class="providers" role="radiogroup" aria-label={t.provider}>
          {#each [["github", "GitHub"], ["gitlab", "GitLab"], ["gitea", "Gitea / Forgejo"]] as [id, label] (id)}
            <button type="button" role="radio" aria-checked={provider === id} class:on={provider === id} onclick={() => setProvider(id as Provider)}>{label}</button>
          {/each}
        </div>
        <label class="field">
          {t.server}
          <input bind:value={host} placeholder="github.com" />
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
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .tabs,
  .providers {
    display: flex;
    gap: 4px;
    padding: 3px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .tabs button,
  .providers button {
    flex: 1;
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
