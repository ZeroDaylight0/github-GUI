<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/Icon.svelte";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { api, type GitBinary } from "$lib/api";
  import { pickFolder, openExternal } from "$lib/folders";
  import { tip } from "$lib/tooltip";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { timeAgo } from "$lib/time";
  import AccountList from "./AccountList.svelte";
  import CloneDialog from "./CloneDialog.svelte";
  import RepoGroups from "./RepoGroups.svelte";
  import CloneOptionsPicker, { emptyChoice, toOptions } from "./CloneOptionsPicker.svelte";

  let { dragging = false }: { dragging?: boolean } = $props();

  const t = $derived(i18n.t.welcome);
  const h = $derived(i18n.t.hub);

  let git = $state<GitBinary | null | undefined>(undefined);
  let cloneOpen = $state(false);
  let cloneUrl = $state("");
  let cloneChoice = $state(emptyChoice());
  let cloning = $state(false);
  let recentQuery = $state("");
  /** The filter appears once the list is long enough to need it. */
  const showRecentFilter = $derived(project.recent.length > 5);
  const recentShown = $derived.by(() => {
    const q = recentQuery.trim().toLowerCase();
    if (!q || !showRecentFilter) return project.recent;
    return project.recent.filter((p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q) || (p.branch ?? "").toLowerCase().includes(q));
  });

  function recentKey(e: KeyboardEvent) {
    if (e.key === "Escape" && recentQuery) {
      e.preventDefault();
      recentQuery = "";
    } else if (e.key === "Enter" && recentShown.length) {
      e.preventDefault();
      project.open(recentShown[0].path);
    }
  }

  const windows = typeof navigator !== "undefined" && /Windows/.test(navigator.userAgent);
  let installingGit = $state(false);

  async function installPortableGit() {
    installingGit = true;
    try {
      git = await api.mingitInstall();
      toasts.ok(h.portableGitDone, git.version);
    } catch (e) {
      toasts.error(h.portableGitFailed, e);
    } finally {
      installingGit = false;
    }
  }

  function checkGit() {
    api
      .gitInfo()
      .then((g) => (git = g))
      .catch(() => (git = null));
  }

  onMount(checkGit);

  const greeting = $derived.by(() => {
    const hour = new Date().getHours();
    if (hour < 5) return t.greetingNight;
    if (hour < 12) return t.greetingMorning;
    if (hour < 18) return t.greetingDay;
    return t.greetingEvening;
  });

  async function choose() {
    const path = await pickFolder();
    if (path) await project.open(path);
  }

  async function createRepo() {
    const path = await pickFolder(t.pickNewFolder);
    if (path) await project.createLocal(path);
  }

  async function initRecent(path: string) {
    await project.createLocal(path);
  }

  async function clone() {
    const url = cloneUrl.trim();
    if (!url) return;
    const parent = await pickFolder(t.pickCloneParent);
    if (!parent) return;
    cloning = true;
    const ok = await project.clone(url, parent, toOptions(cloneChoice));
    cloning = false;
    if (ok) cloneUrl = "";
  }
</script>

{#if cloneOpen}<CloneDialog onclose={() => (cloneOpen = false)} />{/if}

<!-- After installing Git in another window, coming back here finds it. -->
<svelte:window onfocus={() => git === null && checkGit()} />

<div class="welcome">
  <div class="layout">
    <div class="main">
      <header class="hello">
        <h1>{greeting}</h1>
        <p>{t.subtitle}</p>
      </header>

      <section class="drop" class:dragging aria-label={t.dropTitle}>
        <div class="drop-icon"><Icon name="folderDown" size={26} stroke={1.5} /></div>
        <div class="drop-text">
          <div class="drop-title">{t.dropTitle}</div>
          <div class="drop-hint">{t.dropHint}</div>
        </div>
        <button class="primary" onclick={choose} disabled={project.loading} use:tip={h.chooseFolderTip}>{t.chooseFolder}</button>
      </section>

      {#if project.error}
        <div class="error" role="alert">{project.error}</div>
      {/if}

      <div class="cards">
        <section class="card">
          <div class="card-title"><Icon name="plus" />{t.newRepo}</div>
          <p class="card-hint">{h.newRepoHint}</p>
          <button class="secondary" onclick={createRepo} disabled={project.loading} use:tip={h.newRepoTip}>{t.create}</button>
        </section>
        <section class="card">
          <div class="card-title"><Icon name="download" />{t.clone}</div>
          <form class="clone" onsubmit={(e) => (e.preventDefault(), clone())}>
            <label class="sr-wrap">
              <span class="sr-only">{t.cloneUrl}</span>
              <input class="mono" placeholder="https://github.com/owner/repo" bind:value={cloneUrl} disabled={cloning} />
            </label>
            <div class="clone-actions">
              <button class="secondary" disabled={!cloneUrl.trim() || cloning}>
                {#if cloning}<span class="spinner" aria-hidden="true"></span>{t.cloning}{:else}{t.clone}{/if}
              </button>
              <button type="button" class="secondary" onclick={() => (cloneOpen = true)} use:tip={h.fromAccountTip}>
                <Icon name="user" size={13} />{h.fromAccount}
              </button>
            </div>
            <CloneOptionsPicker bind:value={cloneChoice} disabled={cloning} />
          </form>
        </section>
      </div>

      <section class="recent">
        <div class="recent-head">
          <span>{t.recent}</span>
          {#if showRecentFilter}
            <label class="recent-filter">
              <Icon name="search" size={13} />
              <span class="sr-only">{t.filterRecent}</span>
              <input type="search" placeholder={t.filterRecent} bind:value={recentQuery} onkeydown={recentKey} />
            </label>
          {/if}
        </div>
        {#each recentShown as p (p.path)}
          <div class="recent-row">
            <button class="recent-open" onclick={() => project.open(p.path)} use:tip={`${p.path}\n${fmt(t.openedAgo, { when: timeAgo(Math.round(p.openedAt / 1000)) })}`}>
              <span class="status-dot" class:changed={(p.changes ?? 0) > 0} class:nogit={p.isRepo === false}></span>
              <span class="recent-name">{p.name}</span>
              <span class="mono recent-path">{p.path}</span>
              <span class="recent-state">
                {#if p.isRepo === false}
                  <span class="chip">{h.noGit}</span>
                {:else if (p.changes ?? 0) > 0}
                  <span class="chip warn">{fmt(h.changesN, { n: p.changes ?? 0 })}</span>
                {:else if p.isRepo}
                  <span class="chip ok">{h.clean}</span>
                {/if}
              </span>
              <span class="mono recent-branch">{#if p.branch}<Icon name="branch" size={12} />{p.branch}{/if}</span>
            </button>
            <!-- Same width on every row, so the columns of all rows line up. -->
            <span class="recent-extra">
              {#if p.isRepo === false}
                <button class="btn small init-btn" onclick={() => initRecent(p.path)} use:tip={h.initTip}>{h.init}</button>
              {/if}
            </span>
            <button class="recent-x" aria-label={t.remove} use:tip={t.remove} onclick={() => project.forget(p.path)}>
              <Icon name="close" size={13} />
            </button>
          </div>
        {:else}
          <div class="recent-empty">{project.recent.length ? t.noRecentMatch : t.noRecent}</div>
        {/each}
      </section>

      {#if project.recent.length}<RepoGroups />{/if}
    </div>

    <aside class="aside">
      <section class="card">
        <div class="card-title"><Icon name="user" />{h.accounts}</div>
        <AccountList compact />
      </section>

      <section class="card">
        <div class="card-title"><Icon name="terminal" />Git</div>
        {#if git === undefined}
          <span class="spinner"></span>
        {:else if git}
          <div class="kv"><span>{h.gitStatus}</span><span class="chip ok"><Icon name="check" size={10} stroke={2.4} />{h.gitFound}</span></div>
          <div class="kv"><span>{h.gitVersion}</span><span class="mono">{git.version}</span></div>
          <div class="kv"><span>{h.gitSource}</span><span>{git.source === "system" ? h.gitSystem : h.gitBundled}</span></div>
          <div class="mono path-line" use:tip={git.path}>{git.path}</div>
        {:else}
          <p class="card-hint">{h.gitMissingHint}</p>
          <div class="git-actions">
            {#if windows}
              <button class="primary" disabled={installingGit} onclick={installPortableGit} use:tip={h.portableGitHint}>
                {#if installingGit}<span class="spinner"></span>{h.portableGitBusy}{:else}{h.portableGit}{/if}
              </button>
            {/if}
            <button class="secondary" onclick={() => openExternal("https://git-scm.com/downloads")}>{h.installGit}</button>
            <button class="secondary" onclick={checkGit}>{h.checkAgain}</button>
          </div>
        {/if}
      </section>

      <section class="card mode-card">
        <div class="mode-title">{settings.mode === "simple" ? h.modeSimpleTitle : h.modeAdvancedTitle}</div>
        <p>{settings.mode === "simple" ? h.modeSimpleText : h.modeAdvancedText}</p>
        <button class="mode-switch" onclick={() => settings.setMode(settings.mode === "simple" ? "advanced" : "simple")}>
          {settings.mode === "simple" ? h.switchToAdvanced : h.switchToSimple}<Icon name="chevronRight" size={13} />
        </button>
      </section>
    </aside>
  </div>
</div>

<style>
  .welcome {
    flex: 1;
    overflow: auto;
    padding: 32px 32px 40px;
  }

  .layout {
    max-width: 1180px;
    margin: 0 auto;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    gap: 22px;
    align-items: start;
  }

  .main,
  .aside {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 18px;
    animation: rise var(--dur-slow) var(--ease-out) both;
  }

  .aside {
    gap: 14px;
    animation-delay: 60ms;
  }

  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }

  h1 {
    margin: 0;
    font-size: 30px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }

  .hello p {
    margin: 6px 0 0;
    font-size: 14px;
    color: var(--text-muted);
  }

  .drop {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 22px;
    padding: 28px;
    border: 1.5px dashed var(--accent-soft-line);
    border-radius: 14px;
    background: var(--surface-2);
    transition:
      border-color var(--dur-med) var(--ease-out),
      background-color var(--dur-med) var(--ease-out),
      transform var(--dur-med) var(--ease-out);
  }

  .drop.dragging {
    border-color: var(--accent);
    background: var(--selected);
    transform: scale(1.005);
  }

  .drop-icon {
    width: 54px;
    height: 54px;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-text);
    display: grid;
    place-items: center;
  }

  .drop-text {
    flex: 1 1 220px;
  }

  .drop-title {
    font-size: 16px;
    font-weight: 600;
  }

  .drop-hint {
    margin-top: 4px;
    color: var(--text-muted);
  }

  .primary {
    border: 0;
    background: var(--accent);
    color: var(--on-accent);
    font-size: 14px;
    font-weight: 600;
    padding: 11px 18px;
    border-radius: var(--radius-md);
    transition:
      background-color var(--dur-fast),
      transform var(--dur-fast);
  }

  .primary:hover {
    background: var(--accent-hover);
  }

  .primary:active {
    transform: translateY(1px);
  }

  .cards {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 18px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .card-title {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 14px;
    font-weight: 600;
    color: var(--text);
  }

  .card-title :global(svg) {
    color: var(--accent-text);
  }

  .git-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .card-hint {
    margin: 0;
    color: var(--text-muted);
    font-size: 12.5px;
  }

  .card input {
    width: 100%;
    height: 36px;
    padding: 0 10px;
    font-size: 12px;
    background: var(--bg-sunken);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    outline: 0;
    transition: border-color var(--dur-fast);
  }

  .card input:focus {
    border-color: var(--accent);
  }

  .secondary {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    border: 1px solid var(--line-strong);
    background: var(--surface);
    color: var(--text-2);
    font-size: 13px;
    padding: 8px 14px;
    border-radius: var(--radius-sm);
    transition: border-color var(--dur-fast);
  }

  .secondary:hover:not(:disabled) {
    border-color: var(--line-focus);
  }

  .secondary:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .clone {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .clone-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .recent {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .recent-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 48px;
    padding: 8px 10px 8px 14px;
    font-size: 14px;
    font-weight: 600;
  }

  .recent-filter {
    display: flex;
    align-items: center;
    gap: 6px;
    width: min(240px, 50%);
    height: 30px;
    padding: 0 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    color: var(--text-faint);
    font-weight: 400;
    transition: border-color var(--dur-fast);
  }

  .recent-filter:focus-within {
    border-color: var(--accent);
  }

  .recent-filter input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
  }

  .chip.warn {
    background: color-mix(in srgb, var(--warning) 16%, transparent);
    color: var(--warning);
    border-color: transparent;
  }

  .recent-row {
    display: flex;
    align-items: center;
    border-top: 1px solid var(--line);
    transition: background-color var(--dur-fast);
  }

  .recent-row:hover {
    background: var(--surface-2);
  }

  .recent-open {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: 8px minmax(90px, 1fr) minmax(0, 1.5fr) 84px minmax(0, 0.8fr);
    gap: 12px;
    align-items: center;
    height: 46px;
    padding: 0 14px;
    border: 0;
    background: transparent;
    text-align: left;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--success);
  }

  .status-dot.changed {
    background: var(--warning);
  }

  .status-dot.nogit {
    background: var(--text-faint);
  }

  .recent-name {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .recent-path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .recent-state {
    display: flex;
    min-width: 0;
  }

  .recent-extra {
    flex: none;
    width: 96px;
    display: flex;
    justify-content: flex-end;
  }

  .recent-extra:empty {
    pointer-events: none;
  }

  .recent-branch {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    white-space: nowrap;
  }

  .init-btn {
    margin-right: 4px;
  }

  .recent-x {
    display: flex;
    margin-right: 10px;
    padding: 6px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-faint);
    opacity: 0;
    transition: opacity var(--dur-fast);
  }

  .recent-row:hover .recent-x,
  .recent-x:focus-visible {
    opacity: 1;
  }

  .recent-x:hover {
    color: var(--danger);
  }

  .recent-empty {
    padding: 18px 14px 22px;
    border-top: 1px solid var(--line);
    color: var(--text-faint);
  }

  .error {
    padding: 10px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--danger);
    background: var(--danger-soft);
    color: var(--danger-text);
    user-select: text;
  }

  .kv {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    color: var(--text-muted);
  }

  .kv > :last-child {
    color: var(--text);
  }

  .path-line {
    font-size: 11px;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* Always dark, in both themes: the mockup's contrast card. */
  .mode-card {
    background: #15101d;
    border-color: #2b2239;
    color: #f2eef8;
  }

  .mode-title {
    font-size: 15px;
    font-weight: 700;
  }

  .mode-card p {
    margin: 0;
    color: #b9b0c9;
    font-size: 12.5px;
  }

  .mode-switch {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: transparent;
    color: #c4a8ff;
    font-weight: 600;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }

  @media (max-width: 1080px) {
    .layout {
      grid-template-columns: 1fr;
    }
  }

  @media (max-width: 720px) {
    .cards {
      grid-template-columns: 1fr;
    }

    .recent-open {
      grid-template-columns: 8px minmax(0, 1fr) auto;
    }

    .recent-path,
    .recent-branch {
      display: none;
    }
  }
</style>
