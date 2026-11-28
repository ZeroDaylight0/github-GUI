<script lang="ts">
  import Icon from "$lib/components/Icon.svelte";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { pickFolder } from "$lib/folders";

  let { dragging = false }: { dragging?: boolean } = $props();

  const t = $derived(i18n.t.welcome);

  async function choose() {
    const path = await pickFolder();
    if (path) await project.open(path);
  }

  const greeting = $derived.by(() => {
    const h = new Date().getHours();
    if (h < 5) return t.greetingNight;
    if (h < 12) return t.greetingMorning;
    if (h < 18) return t.greetingDay;
    return t.greetingEvening;
  });

  let cloneUrl = $state("");
  let cloning = $state(false);

  async function createRepo() {
    const path = await pickFolder(t.pickNewFolder);
    if (path) await project.createLocal(path);
  }

  async function clone() {
    const url = cloneUrl.trim();
    if (!url) return;
    const parent = await pickFolder(t.pickCloneParent);
    if (!parent) return;
    cloning = true;
    const ok = await project.clone(url, parent);
    cloning = false;
    if (ok) cloneUrl = "";
  }
</script>

<div class="welcome">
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
      <button class="primary" onclick={choose} disabled={project.loading}>{t.chooseFolder}</button>
    </section>

    {#if project.error}
      <div class="error" role="alert">{project.error}</div>
    {/if}

    <div class="cards">
      <section class="card">
        <div class="card-title"><Icon name="plus" />{t.newRepo}</div>
        <p class="card-hint">{t.newRepoHint}</p>
        <button class="secondary" onclick={createRepo} disabled={project.loading}>{t.create}</button>
      </section>
      <section class="card">
        <div class="card-title"><Icon name="download" />{t.clone}</div>
        <form class="clone" onsubmit={(e) => (e.preventDefault(), clone())}>
          <label class="sr-wrap">
            <span class="sr-only">{t.cloneUrl}</span>
            <input class="mono" placeholder="https://github.com/owner/repo" bind:value={cloneUrl} disabled={cloning} />
          </label>
          <button class="secondary" disabled={!cloneUrl.trim() || cloning}>
            {#if cloning}<span class="spinner" aria-hidden="true"></span>{t.cloning}{:else}{t.clone}{/if}
          </button>
        </form>
      </section>
    </div>

    <section class="recent">
      <div class="recent-head">{t.recent}</div>
      {#each project.recent as p (p.path)}
        <div class="recent-row">
          <button class="recent-open" onclick={() => project.open(p.path)}>
            <span class="recent-name">{p.name}</span>
            <span class="mono recent-path">{p.path}</span>
          </button>
          <button class="recent-x" aria-label={t.remove} title={t.remove} onclick={() => project.forget(p.path)}>
            <Icon name="close" size={13} />
          </button>
        </div>
      {:else}
        <div class="recent-empty">{t.noRecent}</div>
      {/each}
    </section>
  </div>
</div>

<style>
  .welcome {
    flex: 1;
    overflow: auto;
    padding: 36px 32px;
  }

  .main {
    max-width: 880px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 20px;
    animation: rise var(--dur-slow) var(--ease-out) both;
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
    padding: 30px;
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

  .recent {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .recent-head {
    padding: 14px;
    font-size: 14px;
    font-weight: 600;
  }

  .clone {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .secondary {
    display: inline-flex;
    align-items: center;
    gap: 8px;
  }

  .spinner {
    width: 12px;
    height: 12px;
    border: 2px solid var(--line-strong);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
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
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.6fr);
    gap: 14px;
    align-items: center;
    height: 46px;
    padding: 0 14px;
    border: 0;
    background: transparent;
    text-align: left;
  }

  .recent-name {
    font-weight: 600;
  }

  .recent-path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    color: var(--text-muted);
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

  .recent-row:hover .recent-x {
    opacity: 1;
  }

  .recent-x:hover {
    color: var(--danger);
  }

  .error {
    padding: 10px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--danger);
    background: var(--danger-soft);
    color: var(--danger-text);
    user-select: text;
  }

  .recent-empty {
    padding: 18px 14px 22px;
    border-top: 1px solid var(--line);
    color: var(--text-faint);
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }

  @media (max-width: 720px) {
    .cards {
      grid-template-columns: 1fr;
    }
  }
</style>
