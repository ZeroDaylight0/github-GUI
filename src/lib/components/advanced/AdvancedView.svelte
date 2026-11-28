<script lang="ts" module>
  export type AdvancedSection =
    | "changes"
    | "history"
    | "branches"
    | "prs"
    | "issues"
    | "actions"
    | "releases"
    | "terminal";
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import Icon, { type IconName } from "../Icon.svelte";
  import HistoryView from "../HistoryView.svelte";
  import BranchesView from "../BranchesView.svelte";
  import BranchPanel from "./BranchPanel.svelte";
  import CommandLog from "./CommandLog.svelte";

  let {
    section = $bindable("changes"),
    simple = false,
    changes,
    header,
    side,
  }: {
    section?: AdvancedSection;
    /** Simple mode keeps the same layout with fewer sections. */
    simple?: boolean;
    changes: Snippet;
    header: Snippet;
    /** Panel next to the rail; defaults to the branch panel. */
    side?: Snippet;
  } = $props();

  const t = $derived(i18n.t.advanced);
  const pending = $derived(project.status?.files.length ?? 0);
  const branch = $derived(project.status?.branch);

  const rail: { id: AdvancedSection; icon: IconName; label: () => string }[] = [
    { id: "changes", icon: "file", label: () => t.changes },
    { id: "history", icon: "history", label: () => t.history },
    { id: "branches", icon: "branch", label: () => t.branches },
    { id: "prs", icon: "pr", label: () => t.prs },
    { id: "issues", icon: "issue", label: () => t.issues },
    { id: "actions", icon: "play", label: () => t.actions },
    { id: "releases", icon: "tag", label: () => t.releases },
    { id: "terminal", icon: "terminal", label: () => t.terminal },
  ];

  const soon = new Set<AdvancedSection>(["prs", "issues", "actions", "releases"]);
  const simpleSections = new Set<AdvancedSection>(["changes", "history"]);
  const items = $derived(simple ? rail.filter((r) => simpleSections.has(r.id)) : rail);

  // Leaving advanced mode while on an advanced-only section falls back to Changes.
  $effect(() => {
    if (simple && !simpleSections.has(section)) section = "changes";
  });
</script>

<div class="adv">
  <nav class="rail" aria-label={t.sections}>
    {#each items as item (item.id)}
      <button
        class="rail-btn"
        class:on={section === item.id}
        aria-label={item.label()}
        aria-current={section === item.id ? "page" : undefined}
        title={item.label()}
        onclick={() => (section = item.id)}
      >
        <Icon name={item.icon} size={17} />
        {#if item.id === "changes" && pending}<span class="num-badge solid rail-badge">{pending > 99 ? "99+" : pending}</span>{/if}
      </button>
    {/each}
    <span class="grow"></span>
    <button class="rail-btn" aria-label={t.repoSettings} title={t.repoSettings} onclick={() => ui.openSettings()}>
      <Icon name="settings" size={17} />
    </button>
  </nav>

  {#if side}{@render side()}{:else}<BranchPanel />{/if}

  <div class="col">
    <header class="top">
      {@render header()}
      <button class="sync" disabled title={t.needsAccount}>
        <Icon name="down" size={14} />{t.pull}
        {#if branch?.behind}<span class="mono n">↓{branch.behind}</span>{/if}
      </button>
      <button class="sync accent" disabled title={t.needsAccount}>
        <Icon name="up" size={14} />{t.push}
        {#if branch?.ahead}<span class="mono n">↑{branch.ahead}</span>{/if}
      </button>
    </header>

    <div class="body">
      {#key section}
        <div class="section" in:fade={{ duration: 140 }}>
          {#if section === "changes"}
            {@render changes()}
          {:else if section === "history"}
            <HistoryView />
          {:else if section === "branches"}
            <BranchesView />
          {:else if section === "terminal"}
            <CommandLog full />
          {:else if soon.has(section)}
            <div class="soon">
              <span class="soon-icon"><Icon name={rail.find((r) => r.id === section)!.icon} size={24} stroke={1.5} /></span>
              <h2>{rail.find((r) => r.id === section)!.label()}</h2>
              <p>{t.soonHint}</p>
            </div>
          {/if}
        </div>
      {/key}
    </div>

    {#if !simple && section !== "terminal"}
      <CommandLog onexpand={() => (section = "terminal")} />
    {/if}
  </div>
</div>

<style>
  .adv {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
  }

  .rail {
    width: 56px;
    flex: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 10px 6px;
    background: var(--bg-sunken);
    border-right: 1px solid var(--line);
  }

  .rail-btn {
    position: relative;
    width: 42px;
    height: 40px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text-faint);
    transition:
      background-color var(--dur-fast),
      color var(--dur-fast);
  }

  .rail-btn:hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .rail-btn.on {
    background: var(--accent-soft);
    color: var(--text);
  }

  .rail-badge {
    position: absolute;
    top: 2px;
    right: 0;
    pointer-events: none;
  }

  .grow {
    flex: 1;
  }

  .col {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .top {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 18px 12px;
  }

  .sync {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 38px;
    padding: 0 14px;
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    background: var(--surface);
    color: var(--text-2);
  }

  .sync.accent {
    background: var(--accent-soft);
    border-color: var(--accent-soft-line);
    color: var(--text);
  }

  .sync:disabled {
    opacity: 0.6;
    cursor: help;
  }

  .n {
    font-size: 0.9em;
    color: var(--accent-text);
  }

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    padding: 0 18px 14px;
  }

  .section {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .soon {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    text-align: center;
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-lg);
    color: var(--text-muted);
  }

  .soon-icon {
    width: 52px;
    height: 52px;
    display: grid;
    place-items: center;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .soon h2 {
    margin: 6px 0 0;
    font-size: 1.3em;
    color: var(--text);
  }

  .soon p {
    max-width: 420px;
    margin: 0;
  }
</style>
