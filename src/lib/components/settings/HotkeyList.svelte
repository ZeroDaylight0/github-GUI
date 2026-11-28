<script lang="ts">
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { actionOrder, comboFromEvent, shortcuts, type ActionId } from "$lib/stores/shortcuts.svelte";

  const t = $derived(i18n.t.settings);
  let editing = $state<ActionId | null>(null);
  let warning = $state<string | null>(null);

  function start(id: ActionId) {
    editing = id;
    warning = null;
    shortcuts.recording = true;
  }

  function stop() {
    editing = null;
    shortcuts.recording = false;
  }

  function onKey(e: KeyboardEvent) {
    if (!editing) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape" && !e.ctrlKey && !e.shiftKey && !e.altKey) return stop();
    if (e.key === "Backspace" && !e.ctrlKey && !e.shiftKey && !e.altKey) {
      shortcuts.clear(editing);
      return stop();
    }
    const combo = comboFromEvent(e);
    if (!combo) return;
    const other = shortcuts.conflictFor(editing, combo);
    warning = other ? fmt(t.conflict, { action: i18n.t.actions[other] }) : null;
    shortcuts.set(editing, combo);
    stop();
  }

  const keys = (combo: string) => (combo ? combo.split("+") : []);
</script>

<svelte:window onkeydowncapture={onKey} />

<p class="intro">{t.hotkeysHint}</p>
{#if warning}<p class="warn">{warning}</p>{/if}

<div class="list">
  {#each actionOrder as id (id)}
    <div class="item">
      <span class="name">{i18n.t.actions[id]}</span>
      <button class="combo" class:editing={editing === id} onclick={() => (editing === id ? stop() : start(id))}>
        {#if editing === id}
          <span class="recording">{t.pressKeys}</span>
        {:else if shortcuts.map[id]}
          {#each keys(shortcuts.map[id]) as k, i (i)}
            {#if i > 0}<span class="plus">+</span>{/if}<kbd>{k}</kbd>
          {/each}
        {:else}
          <span class="none">{t.none}</span>
        {/if}
      </button>
    </div>
  {/each}
</div>

<button class="reset" onclick={() => shortcuts.reset()}>{t.resetHotkeys}</button>

<style>
  .intro {
    margin: 0 0 12px;
    color: var(--text-muted);
  }

  .warn {
    margin: 0 0 12px;
    color: var(--warning);
  }

  .list {
    display: flex;
    flex-direction: column;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 8px 0;
    border-bottom: 1px solid var(--line);
  }

  .name {
    flex: 1;
  }

  .combo {
    min-width: 170px;
    min-height: 32px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    padding: 4px 8px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
    transition:
      border-color var(--dur-fast),
      background-color var(--dur-fast);
  }

  .combo:hover {
    border-color: var(--line-strong);
  }

  .combo.editing {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  kbd {
    min-width: 22px;
    padding: 2px 7px;
    font-family: var(--font-mono);
    font-size: 0.85em;
    text-align: center;
    border: 1px solid var(--line-strong);
    border-bottom-width: 2px;
    border-radius: 6px;
    background: var(--surface-2);
  }

  .plus {
    color: var(--text-faint);
    font-size: 0.85em;
  }

  .recording {
    color: var(--accent-text);
    animation: pulse 1.2s ease-in-out infinite;
  }

  @keyframes pulse {
    50% {
      opacity: 0.45;
    }
  }

  .none {
    color: var(--text-faint);
  }

  .reset {
    margin-top: 16px;
    padding: 8px 14px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text-2);
  }

  .reset:hover {
    border-color: var(--line-focus);
  }
</style>
