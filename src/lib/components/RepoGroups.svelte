<script lang="ts">
  import { slide } from "svelte/transition";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { workspace, type RepoGroup } from "$lib/stores/workspace.svelte";
  import { tip } from "$lib/tooltip";
  import Icon from "./Icon.svelte";

  const t = $derived(i18n.t.hub);
  let creating = $state(false);
  let newName = $state("");
  let renaming = $state<string | null>(null);
  let renameTo = $state("");

  function create() {
    const name = newName.trim();
    if (!name) return;
    // A new group starts with the repository that is open, if any.
    workspace.addGroup(name, project.repo?.isRepo ? [project.repo.path] : []);
    newName = "";
    creating = false;
  }

  const candidates = (g: RepoGroup) => project.recent.filter((r) => r.isRepo !== false && !g.paths.includes(r.path));
  const counts = (id: string) => {
    const items = workspace.run?.id === id ? workspace.run.items : [];
    return { ok: items.filter((i) => i.state === "ok").length, failed: items.filter((i) => i.state === "failed").length, total: items.length };
  };
</script>

<section class="groups" aria-labelledby="groups-title">
  <div class="head">
    <h2 id="groups-title">{t.groups}</h2>
    <span class="hint">{t.groupsHint}</span>
    <button class="btn small" onclick={() => (creating = !creating)}><Icon name="plus" size={12} />{t.groupNew}</button>
  </div>

  {#if creating}
    <form class="row" transition:slide={{ duration: 140 }} onsubmit={(e) => (e.preventDefault(), create())}>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="input" placeholder={t.groupNamePlaceholder} bind:value={newName} aria-label={t.groupName} autofocus />
      <button class="btn small primary" disabled={!newName.trim()}>{t.groupCreate}</button>
    </form>
  {/if}

  {#each workspace.groups as g (g.id)}
    {@const c = counts(g.id)}
    <div class="group">
      <div class="g-head">
        {#if renaming === g.id}
          <form class="row" onsubmit={(e) => (e.preventDefault(), workspace.renameGroup(g.id, renameTo), (renaming = null))}>
            <!-- svelte-ignore a11y_autofocus -->
            <input class="input" bind:value={renameTo} aria-label={t.groupName} autofocus onblur={() => (renaming = null)} />
          </form>
        {:else}
          <button class="g-name" ondblclick={() => ((renaming = g.id), (renameTo = g.name))} use:tip={t.groupRenameHint}>{g.name}</button>
        {/if}
        <span class="count">{fmt(t.groupCount, { n: g.paths.length })}</span>
        <span class="grow"></span>
        <button class="btn small" disabled={!g.paths.length} onclick={() => workspace.openGroup(g.id)} use:tip={t.groupOpenHint}><Icon name="folder" size={12} />{t.groupOpen}</button>
        <button class="btn small" disabled={!g.paths.length || workspace.running} onclick={() => workspace.syncGroup(g.id, "fetch")}><Icon name="fetch" size={12} />{t.groupFetch}</button>
        <button class="btn small" disabled={!g.paths.length || workspace.running} onclick={() => workspace.syncGroup(g.id, "pull")}><Icon name="down" size={12} />{t.groupPull}</button>
        <button class="btn small icon" aria-label={fmt(t.groupDelete, { name: g.name })} use:tip={fmt(t.groupDelete, { name: g.name })} onclick={() => workspace.removeGroup(g.id)}><Icon name="trash" size={12} /></button>
      </div>

      <div class="chips">
        {#each g.paths as p (p)}
          {@const r = workspace.run?.id === g.id ? workspace.run.items.find((i) => i.path === p) : undefined}
          <span class="chip repo" class:ok={r?.state === "ok"} class:bad={r?.state === "failed"} use:tip={r?.message ?? p}>
            {#if r?.state === "running"}<span class="spinner tiny"></span>{:else if r?.state === "ok"}<Icon name="check" size={10} />{:else if r?.state === "failed"}<Icon name="warning" size={10} />{/if}
            {workspace.name(p)}
            <button class="x" aria-label={fmt(t.groupRemoveRepo, { name: workspace.name(p) })} onclick={() => workspace.toggleInGroup(g.id, p)}><Icon name="close" size={9} /></button>
          </span>
        {/each}
        {#if candidates(g).length}
          <select
            class="input add"
            aria-label={t.groupAddRepo}
            onchange={(e) => {
              const v = e.currentTarget.value;
              if (v) workspace.toggleInGroup(g.id, v);
              e.currentTarget.value = "";
            }}
          >
            <option value="">{t.groupAddRepo}</option>
            {#each candidates(g) as r (r.path)}<option value={r.path}>{r.name}</option>{/each}
          </select>
        {/if}
      </div>

      {#if c.total && !workspace.running}
        <p class="result" class:bad={c.failed > 0} role="status">
          {c.failed ? fmt(t.groupDoneFailed, { ok: c.ok, failed: c.failed }) : fmt(t.groupDone, { n: c.ok })}
        </p>
      {/if}
    </div>
  {:else}
    {#if !creating}<p class="empty">{t.groupsEmpty}</p>{/if}
  {/each}
</section>

<style>
  .groups {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  h2 {
    margin: 0;
    font-size: 14px;
  }

  .hint,
  .count,
  .empty {
    font-size: 12px;
    color: var(--text-faint);
  }

  .head .hint {
    flex: 1;
  }

  .empty {
    margin: 0;
  }

  .row {
    display: flex;
    gap: 8px;
  }

  .row .input {
    flex: 1;
    height: 30px;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .g-head {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .g-name {
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font-weight: 600;
    font-size: 13.5px;
  }

  .grow {
    flex: 1;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .repo {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .x {
    display: grid;
    place-items: center;
    padding: 0;
    border: 0;
    background: none;
    color: var(--text-faint);
  }

  .x:hover {
    color: var(--text);
  }

  .add {
    width: auto;
    height: 26px;
    font-size: 12px;
  }

  .spinner.tiny {
    width: 10px;
    height: 10px;
  }

  .result {
    margin: 0;
    font-size: 12px;
    color: var(--text-muted);
  }

  .result.bad {
    color: var(--danger, #e5484d);
  }
</style>
