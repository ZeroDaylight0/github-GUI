<script lang="ts">
  import { toasts } from "$lib/stores/toasts.svelte";
  import { tip } from "$lib/tooltip";
  import { api, type Branch } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { safety } from "$lib/stores/safety.svelte";
  import { project } from "$lib/stores/project.svelte";
  import Icon from "./Icon.svelte";
  import { settings } from "$lib/stores/settings.svelte";

  const t = $derived(i18n.t.advanced);

  let branches = $state<Branch[]>([]);
  let name = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);
  let confirming = $state<string | null>(null);
  let forceFor = $state<string | null>(null);

  let query = $state("");
  /** The filter shows once there are enough branches to scroll through. */
  const showFilter = $derived(branches.length > 8);
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q || !showFilter) return branches;
    // The current branch always stays in view.
    return branches.filter((b) => b.current || b.name.toLowerCase().includes(q));
  });
  const local = $derived(shown.filter((b) => !b.remote));
  const remote = $derived(shown.filter((b) => b.remote));

  async function load() {
    if (!project.repo) return;
    try {
      branches = await api.repoBranches(project.repo.path);
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    void project.status;
    load();
  });

  async function act(fn: () => Promise<void>) {
    busy = true;
    error = null;
    try {
      await fn();
      await load();
      await project.refresh();
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  const create = () =>
    act(async () => {
      await api.branchCreate(project.repo!.path, name.trim(), true);
      name = "";
    });

  const checkout = async (b: Branch) => {
    if (await safety.allow(project.repo!.path, { kind: "checkout", target: b.name })) await act(() => api.branchCheckout(project.repo!.path, b.name));
  };
  const h = $derived(i18n.t.hub);
  const merge = async (b: Branch) => {
    if (!(await safety.allow(project.repo!.path, { kind: "merge", source: b.name }))) return;
    await act(async () => {
      try {
        await api.branchMerge(project.repo!.path, b.name, false);
        toasts.ok(fmt(h.mergedInto, { name: b.name }));
      } catch (e) {
        await project.refresh();
        toasts.error(h.mergeConflict, e);
      }
    });
  };

  const rebase = async (b: Branch) => {
    if (!(await safety.allow(project.repo!.path, { kind: "rebase", onto: b.name }))) return;
    await act(async () => {
      try {
        await api.branchRebase(project.repo!.path, b.name);
        toasts.ok(fmt(h.rebasedOnto, { name: b.name }));
      } catch (e) {
        await project.refresh();
        toasts.error(h.mergeConflict, e);
      }
    });
  };

  async function remove(b: Branch) {
    if (settings.confirmDangerous && confirming !== b.name && forceFor !== b.name) {
      confirming = b.name;
      return;
    }
    const force = forceFor === b.name;
    if (force && !(await safety.allow(project.repo!.path, { kind: "deleteBranch", name: b.name }))) return;
    act(async () => {
      try {
        await api.branchDelete(project.repo!.path, b.name, force);
        confirming = null;
        forceFor = null;
      } catch (e) {
        // git refuses -d for unmerged work; offer an explicit force delete instead of failing silently.
        if (!force && String(e).includes("not fully merged")) {
          forceFor = b.name;
          confirming = null;
          return;
        }
        throw e;
      }
    });
  }
</script>

<div class="branches">
  <section class="panel">
    <form
      class="create"
      onsubmit={(e) => {
        e.preventDefault();
        if (name.trim()) create();
      }}
    >
      <label class="new-branch">
        <span class="sr-only">{t.branchName}</span>
        <Icon name="branch" />
        <input class="mono" placeholder={t.newBranch} bind:value={name} />
      </label>
      <button class="primary" disabled={!name.trim() || busy}>{t.createAndSwitch}</button>
    </form>

    {#if error}
      <div class="error" role="alert">{error}</div>
    {/if}

    {#if showFilter}
      <label class="filter">
        <Icon name="search" size={13} />
        <span class="sr-only">{t.findBranch}</span>
        <input type="search" class="mono" placeholder={t.findBranch} bind:value={query} onkeydown={(e) => e.key === "Escape" && query && (e.preventDefault(), (query = ""))} />
        {#if query.trim()}<span class="count">{local.length + remote.length} / {branches.length}</span>{/if}
      </label>
    {/if}

    <div class="group-title">{t.local}</div>
    {#each local as b (b.name)}
      <div class="row" class:current={b.current}>
        <span class="dot" class:on={b.current}></span>
        <span class="mono name">{b.name}</span>
        {#if b.current}
          <span class="badge">{t.current}</span>
        {:else if b.upstream}
          <span class="meta">{fmt(t.tracks, { name: b.upstream })}</span>
        {/if}
        <span class="grow"></span>
        {#if !b.current}
          <button class="ghost" disabled={busy} onclick={() => checkout(b)}>{t.switchTo}</button>
          <button class="ghost" disabled={busy} onclick={() => merge(b)} use:tip={h.mergeHint}>{h.mergeInto}</button>
          <button class="ghost" disabled={busy} onclick={() => rebase(b)} use:tip={h.rebaseHint}>{h.rebaseOnto}</button>
          <button class="ghost danger" class:armed={confirming === b.name || forceFor === b.name} disabled={busy} onclick={() => remove(b)}>
            {t.delete}
          </button>
        {/if}
        <span class="mono meta oid">{b.oid}</span>
      </div>
      {#if confirming === b.name}
        <div class="confirm">{fmt(t.confirmDelete, { name: b.name })}</div>
      {:else if forceFor === b.name}
        <div class="confirm danger-text">{t.forceDelete}</div>
      {/if}
    {/each}

    {#if remote.length}
      <div class="group-title">{t.remote}</div>
      {#each remote as b (b.name)}
        <div class="row">
          <span class="dot"></span>
          <span class="mono name muted">{b.name}</span>
          <span class="grow"></span>
          <button class="ghost" disabled={busy} onclick={() => checkout(b)}>{t.switchTo}</button>
          <span class="mono meta oid">{b.oid}</span>
        </div>
      {/each}
    {/if}
  </section>
</div>

<style>
  .branches {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  .panel {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .create {
    display: flex;
    gap: 10px;
    margin-bottom: 8px;
  }

  .new-branch {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 12px;
    color: var(--text-faint);
    background: var(--bg-sunken);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .new-branch:focus-within {
    border-color: var(--accent);
  }

  .new-branch input {
    min-width: 0;
    height: 100%;
    padding: 0;
    flex: 1;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
  }

  .primary {
    padding: 0 16px;
    border: 0;
    border-radius: var(--radius-sm);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }

  .primary:disabled {
    opacity: 0.45;
  }

  .filter {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin-top: 4px;
    padding: 0 10px;
    color: var(--text-faint);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
  }

  .filter:focus-within {
    border-color: var(--accent);
  }

  .filter input {
    flex: 1;
    min-width: 0;
    height: 100%;
    padding: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
  }

  .filter .count {
    font-size: 11.5px;
    font-variant-numeric: tabular-nums;
  }

  .group-title {
    padding: 16px 8px 6px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 40px;
    padding: 0 8px;
    border-radius: 8px;
  }

  .row:hover {
    background: var(--surface-2);
  }

  .row.current {
    background: var(--selected);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--line-strong);
  }

  .dot.on {
    background: var(--accent-text);
  }

  .name {
    font-size: 12.5px;
  }

  .muted {
    color: var(--text-muted);
  }

  .badge {
    padding: 1px 8px;
    font-size: 11px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .meta {
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .oid {
    flex: none;
    width: 62px;
    text-align: right;
  }

  .grow {
    flex: 1;
  }

  .ghost {
    padding: 5px 10px;
    font-size: 12px;
    border: 1px solid var(--line-strong);
    border-radius: 7px;
    background: var(--surface);
    color: var(--text-2);
    opacity: 0;
    transition: opacity var(--dur-fast);
  }

  .row:hover .ghost,
  .ghost.armed {
    opacity: 1;
  }

  .ghost.danger:hover,
  .ghost.armed {
    border-color: var(--danger);
    color: var(--danger-text);
  }

  .confirm {
    margin: 2px 8px 6px 26px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .danger-text {
    color: var(--danger-text);
  }

  .error {
    margin: 8px 0;
    padding: 10px 12px;
    border: 1px solid var(--danger);
    border-radius: 8px;
    background: var(--danger-soft);
    color: var(--danger-text);
    user-select: text;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
