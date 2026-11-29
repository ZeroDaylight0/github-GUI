<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { workspace } from "$lib/stores/workspace.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { tip } from "$lib/tooltip";
  import Icon from "./Icon.svelte";

  const t = $derived(i18n.t.hub);
  const active = $derived(project.repo?.path ?? null);
  let previous: string | null = null;
  let dragging = $state<number | null>(null);

  onMount(() => {
    const offs = [
      shortcuts.on("nextTab", () => void workspace.cycle(1)),
      shortcuts.on("prevTab", () => void workspace.cycle(-1)),
      shortcuts.on("closeTab", () => active && void workspace.closeTab(active)),
    ];
    return () => offs.forEach((off) => off());
  });

  // Every repository that opens gets a tab, next to the one it was opened from.
  $effect(() => {
    const p = active;
    // Only the open repository is tracked: closing a tab must not bring it back.
    untrack(() => p && workspace.noteOpened(p, previous ?? undefined));
    previous = p;
  });

  // Tabs pattern: arrows move between tabs, Delete closes one (Ctrl+W works everywhere).
  function keys(e: KeyboardEvent, i: number) {
    const n = workspace.tabs.length;
    const go = { ArrowRight: i + 1, ArrowLeft: i - 1, Home: 0, End: n - 1 }[e.key];
    if (go !== undefined) {
      e.preventDefault();
      const tabs = (e.currentTarget as HTMLElement).closest(".tabs")?.querySelectorAll<HTMLElement>('[role="tab"]');
      tabs?.[(go + n) % n]?.focus();
    } else if (e.key === "Delete") {
      e.preventDefault();
      workspace.closeTab(workspace.tabs[i]);
    }
  }

  function drop(to: number) {
    if (dragging !== null && dragging !== to) workspace.move(dragging, to);
    dragging = null;
  }
</script>

{#if workspace.tabs.length}
  <div class="tabs" role="tablist" aria-label={t.tabs} data-tauri-drag-region>
    {#each workspace.tabs as path, i (path)}
      {@const on = path === active && !ui.settingsOpen}
      <div
        class="tab"
        class:on
        class:drag={dragging === i}
        role="presentation"
        draggable="true"
        ondragstart={() => (dragging = i)}
        ondragover={(e) => e.preventDefault()}
        ondrop={() => drop(i)}
        ondragend={() => (dragging = null)}
      >
        <button
          role="tab"
          aria-selected={on}
          tabindex={path === (active ?? workspace.tabs[0]) ? 0 : -1}
          class="label"
          use:tip={path}
          onclick={() => (ui.closeSettings(), workspace.activate(path))}
          onauxclick={(e) => e.button === 1 && workspace.closeTab(path)}
          onkeydown={(e) => keys(e, i)}
        >
          {#if on && project.loading}<span class="spinner"></span>{:else}<Icon name="folder" size={12} />{/if}
          <span class="name">{workspace.name(path)}</span>
        </button>
        <!-- Mouse shortcut only: inside a tab list the keyboard closes tabs with Delete. -->
        <button class="x" tabindex="-1" aria-hidden="true" use:tip={fmt(t.closeTab, { name: workspace.name(path) })} onclick={() => workspace.closeTab(path)}>
          <Icon name="close" size={10} />
        </button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .tabs {
    display: flex;
    align-items: center;
    gap: 2px;
    min-width: 0;
    flex: 0 1 auto;
    overflow-x: auto;
    scrollbar-width: none;
    padding: 0 4px;
  }

  .tabs::-webkit-scrollbar {
    display: none;
  }

  .tab {
    display: flex;
    align-items: center;
    flex: none;
    max-width: 180px;
    height: 28px;
    border-radius: 7px;
    color: var(--text-muted);
    transition:
      background-color var(--dur-fast),
      color var(--dur-fast);
  }

  .tab:hover {
    background: var(--surface-2);
    color: var(--text-2);
  }

  .tab.on {
    background: var(--surface);
    color: var(--text);
    box-shadow: inset 0 0 0 1px var(--line);
  }

  .tab.drag {
    opacity: 0.5;
  }

  .label {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    height: 100%;
    padding: 0 4px 0 10px;
    border: 0;
    background: none;
    color: inherit;
    font-size: 12.5px;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .x {
    width: 20px;
    height: 20px;
    margin-right: 4px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 5px;
    background: none;
    color: var(--text-faint);
    opacity: 0;
  }

  .tab:hover .x,
  .tab.on .x,
  .x:focus-visible {
    opacity: 1;
  }

  .x:hover {
    background: var(--surface-3, var(--line));
    color: var(--text);
  }
</style>
