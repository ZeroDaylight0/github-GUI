<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type RemoteRepoSummary } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { pickFolder } from "$lib/folders";
  import { timeAgo } from "$lib/time";
  import Icon from "./Icon.svelte";
  import CloneOptionsPicker, { emptyChoice, toOptions } from "./CloneOptionsPicker.svelte";

  let { onclose }: { onclose: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let accountId = $state(accounts.current?.id ?? "");
  let repos = $state<RemoteRepoSummary[]>([]);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let query = $state("");
  let url = $state("");
  let cloning = $state<string | null>(null);
  let choice = $state(emptyChoice());

  const shown = $derived(
    repos.filter((r) => !query.trim() || r.fullName.toLowerCase().includes(query.trim().toLowerCase())),
  );

  async function load() {
    if (!accountId) return;
    loading = true;
    error = null;
    try {
      repos = await api.hostingUserRepos(accountId);
    } catch (e) {
      error = String(e);
      repos = [];
    } finally {
      loading = false;
    }
  }

  onMount(load);

  async function clone(cloneUrl: string) {
    const parent = await pickFolder(i18n.t.welcome.pickCloneParent);
    if (!parent) return;
    cloning = cloneUrl;
    const ok = await project.clone(cloneUrl, parent, toOptions(choice));
    cloning = null;
    if (ok) onclose();
    else error = project.error;
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog wide" role="dialog" aria-modal="true" aria-labelledby="clone-title" transition:scale={{ start: 0.97, duration: 160 }}>
    <div class="head">
      <h2 id="clone-title">{t.cloneTitle}</h2>
      <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={onclose}><Icon name="close" size={13} /></button>
    </div>

    {#if accounts.list.length}
      <div class="bar">
        <select class="input acc" bind:value={accountId} onchange={load} aria-label={t.account}>
          {#each accounts.list as a (a.id)}<option value={a.id}>{a.login} · {a.host}</option>{/each}
        </select>
        <input class="input" placeholder={t.filterRepos} bind:value={query} aria-label={t.filterRepos} />
      </div>
      <div class="repos">
        {#if loading}
          <div class="state"><span class="spinner"></span>{t.loading}</div>
        {:else}
          {#each shown as r (r.fullName)}
            <button class="repo" onclick={() => clone(r.cloneUrl)} disabled={cloning !== null}>
              <span class="r-main">
                <span class="r-name">{r.fullName}</span>
                {#if r.description}<span class="r-desc">{r.description}</span>{/if}
              </span>
              {#if r.private}<span class="chip"><Icon name="lock" size={10} />{t.private}</span>{/if}
              <span class="r-time">{timeAgo(r.updatedAt)}</span>
              {#if cloning === r.cloneUrl}<span class="spinner"></span>{:else}<Icon name="download" size={14} />{/if}
            </button>
          {:else}
            <div class="state">{t.noRepos}</div>
          {/each}
        {/if}
      </div>
    {:else}
      <p class="muted">{t.cloneNeedsAccount}</p>
      <button class="btn primary" onclick={() => accounts.openDialog()}><Icon name="user" size={14} />{t.addAccount}</button>
    {/if}

    <form class="by-url" onsubmit={(e) => (e.preventDefault(), url.trim() && clone(url.trim()))}>
      <label class="field grow">
        {t.orUrl}
        <input class="mono" placeholder="https://github.com/owner/repo.git" bind:value={url} />
      </label>
      <button class="btn" disabled={!url.trim() || cloning !== null}>{i18n.t.welcome.clone}</button>
    </form>
    <CloneOptionsPicker bind:value={choice} disabled={cloning !== null} />
    {#if cloning && project.progress}<p class="progress mono">{project.progress.text}</p>{/if}

    {#if error}<div class="error-box">{error}</div>{/if}
  </div>
</div>

<style>
  .wide {
    width: min(640px, 100%);
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .bar {
    display: flex;
    gap: 8px;
  }

  .acc {
    width: 220px;
    flex: none;
  }

  .repos {
    display: flex;
    flex-direction: column;
    max-height: 320px;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .repo {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .repo:last-child {
    border-bottom: 0;
  }

  .repo:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }

  .r-main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .r-name {
    font-weight: 600;
  }

  .r-desc,
  .r-time {
    font-size: 11.5px;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .state {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 18px 12px;
    color: var(--text-faint);
  }

  .by-url {
    display: flex;
    align-items: flex-end;
    gap: 8px;
  }

  .grow {
    flex: 1;
  }

  .progress {
    margin: 0;
    font-size: 11.5px;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
