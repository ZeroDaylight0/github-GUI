<script lang="ts" module>
  export type AdvancedSection =
    | "changes"
    | "history"
    | "branches"
    | "prs"
    | "issues"
    | "actions"
    | "releases"
    | "workspaces"
    | "bisect"
    | "safety"
    | "doctor"
    | "tools"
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
  import HostingView from "../HostingView.svelte";
  import RepoTools from "../RepoTools.svelte";
  import WorkspacesView from "../stage/WorkspacesView.svelte";
  import BisectView from "../stage/BisectView.svelte";
  import SafetyView from "../stage/SafetyView.svelte";
  import DoctorView from "../stage/DoctorView.svelte";
  import PublishDialog from "../PublishDialog.svelte";
  import { tip } from "$lib/tooltip";
  import { fly } from "svelte/transition";
  import { onMount } from "svelte";
  import { ai } from "$lib/stores/ai.svelte";
  import AiChat from "../ai/AiChat.svelte";

  import { shortcuts } from "$lib/stores/shortcuts.svelte";

  onMount(() => void ai.init());
  $effect(() => shortcuts.on("aiChat", () => ai.togglePanel()));
  const chatTip = $derived(`${i18n.t.hub.aiChat}${shortcuts.map.aiChat ? ` (${shortcuts.map.aiChat})` : ""}`);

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
    { id: "workspaces", icon: "layers", label: () => i18n.t.stage.workspaces },
    { id: "bisect", icon: "split", label: () => i18n.t.stage.bisect },
    { id: "safety", icon: "shield", label: () => i18n.t.stage.safety },
    { id: "doctor", icon: "pulse", label: () => i18n.t.stage.doctor },
    { id: "tools", icon: "box", label: () => i18n.t.hub.tools },
    { id: "terminal", icon: "terminal", label: () => t.terminal },
  ];

  const h = $derived(i18n.t.hub);
  const hosted = new Set<AdvancedSection>(["prs", "issues", "actions", "releases"]);
  const hasRemote = $derived((project.repo?.remotes.length ?? 0) > 0);
  let publishOpen = $state(false);
  const simpleSections = new Set<AdvancedSection>(["changes", "history"]);
  const items = $derived(simple ? rail.filter((r) => simpleSections.has(r.id)) : rail);

  // Leaving advanced mode while on an advanced-only section falls back to Changes.
  $effect(() => {
    if (simple && !simpleSections.has(section)) section = "changes";
  });
</script>

{#if publishOpen}<PublishDialog onclose={() => (publishOpen = false)} />{/if}

<div class="adv">
  {#if !simple}
  <nav class="rail" aria-label={t.sections}>
    {#each items as item (item.id)}
      <button
        class="rail-btn"
        class:on={section === item.id}
        aria-label={item.label()}
        aria-current={section === item.id ? "page" : undefined}
        use:tip={item.label()}
        onclick={() => (section = item.id)}
      >
        <Icon name={item.icon} size={17} />
        {#if item.id === "changes" && pending}<span class="num-badge solid rail-badge">{pending > 99 ? "99+" : pending}</span>{/if}
      </button>
    {/each}
    <span class="sep" aria-hidden="true"></span>
    <button
      class="rail-btn ai-btn"
      class:on={ai.panelOpen}
      aria-label={h.aiChat}
      aria-pressed={ai.panelOpen}
      use:tip={chatTip}
      onclick={() => ai.togglePanel()}
    >
      <Icon name="sparkle" size={17} />
      {#if ai.busy && !ai.panelOpen}<span class="ai-dot"></span>{/if}
    </button>
    <span class="grow"></span>
    <button class="rail-btn" aria-label={t.repoSettings} use:tip={t.repoSettings} onclick={() => ui.openSettings()}>
      <Icon name="settings" size={17} />
    </button>
  </nav>
  {/if}

  {#if side}{@render side()}{:else}<BranchPanel />{/if}

  <div class="col">
    <header class="top">
      {@render header()}
      {#if simple}
        <button class="sync icon-only" class:accent={ai.panelOpen} aria-label={h.aiChat} aria-pressed={ai.panelOpen} use:tip={chatTip} onclick={() => ai.togglePanel()}>
          <Icon name="sparkle" size={15} />
        </button>
      {/if}
      {#if hasRemote}
        <button class="sync icon-only" disabled={!!project.syncing} use:tip={h.fetchHint} aria-label={h.fetch} onclick={() => project.fetch()}>
          {#if project.syncing === "fetch"}<span class="spinner"></span>{:else}<Icon name="fetch" size={15} />{/if}
        </button>
        <button class="sync" disabled={!!project.syncing} use:tip={h.pullHint} onclick={() => project.pull()}>
          {#if project.syncing === "pull"}<span class="spinner"></span>{:else}<Icon name="down" size={14} />{/if}{t.pull}
          {#if branch?.behind}<span class="num-badge">{branch.behind}</span>{/if}
        </button>
        <button class="sync accent" disabled={!!project.syncing || branch?.unborn} use:tip={branch?.upstream ? h.pushHint : h.publishBranchHint} onclick={() => project.push()}>
          {#if project.syncing === "push"}<span class="spinner"></span>{:else}<Icon name="up" size={14} />{/if}{branch?.upstream ? t.push : h.publishBranch}
          {#if branch?.ahead}<span class="num-badge solid">{branch.ahead}</span>{/if}
        </button>
      {:else}
        <button class="sync accent" onclick={() => (publishOpen = true)} use:tip={h.publishRepoHint}>
          <Icon name="upload" size={14} />{h.publishRepo}
        </button>
      {/if}
    </header>

    {#if simple}
      <div class="simple-tabs" role="tablist">
        {#each items as item (item.id)}
          <button role="tab" aria-selected={section === item.id} class:on={section === item.id} onclick={() => (section = item.id)}>
            <Icon name={item.icon} size={14} />{item.label()}
            {#if item.id === "changes" && pending}<span class="num-badge">{pending > 99 ? "99+" : pending}</span>{/if}
          </button>
        {/each}
      </div>
    {/if}

    <div class="body">
      {#key section}
        <div class="section" in:fade={{ duration: 140 }}>
          {#if section === "changes"}
            {@render changes()}
          {:else if section === "history"}
            <HistoryView />
          {:else if section === "branches"}
            <BranchesView />
          {:else if section === "workspaces"}
            <WorkspacesView />
          {:else if section === "bisect"}
            <BisectView />
          {:else if section === "safety"}
            <SafetyView />
          {:else if section === "doctor"}
            <DoctorView />
          {:else if section === "tools"}
            <RepoTools />
          {:else if section === "terminal"}
            <CommandLog full />
          {:else if hosted.has(section)}
            <HostingView kind={section as "prs" | "issues" | "actions" | "releases"} />
          {/if}
        </div>
      {/key}
    </div>

    {#if !simple && section !== "terminal"}
      <CommandLog onexpand={() => (section = "terminal")} />
    {/if}
  </div>

  {#if ai.panelOpen}
    <div class="ai-wrap" transition:fly={{ x: 24, duration: 180 }}>
      <AiChat />
    </div>
  {/if}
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
    overflow-y: auto;
    scrollbar-width: none;
    background: var(--bg-sunken);
    border-right: 1px solid var(--line);
  }

  .rail-btn {
    flex: none;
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

  .sep {
    width: 24px;
    height: 1px;
    margin: 4px 0;
    background: var(--line);
  }

  .ai-btn.on {
    color: var(--accent-text);
  }

  .ai-dot {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }

  .ai-wrap {
    flex: none;
    display: flex;
    min-height: 0;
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

  .sync:hover:not(:disabled) {
    border-color: var(--line-focus);
    color: var(--text);
  }

  .sync:disabled {
    opacity: 0.6;
    cursor: default;
  }

  .sync.icon-only {
    width: 38px;
    padding: 0;
    justify-content: center;
  }

  .simple-tabs {
    display: flex;
    gap: 4px;
    margin: 0 18px 12px;
    padding: 3px;
    align-self: flex-start;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .simple-tabs button {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 14px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    font-weight: 500;
  }

  .simple-tabs button.on {
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.15);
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

</style>
