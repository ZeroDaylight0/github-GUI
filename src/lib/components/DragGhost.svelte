<script lang="ts">
  import { dnd } from "$lib/dnd.svelte";
  import { i18n, plural } from "$lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";
</script>

{#if dnd.active}
  <div class="ghost" class:ok={!!dnd.over} style:transform="translate({dnd.active.x + 14}px, {dnd.active.y + 10}px)">
    <Icon name="file" size={13} />
    <span class="label mono">{dnd.active.payload.length > 1 ? plural(i18n.t.files.files, dnd.active.payload.length, i18n.locale) : dnd.active.label}</span>
    {#if dnd.active.payload.length > 1}<span class="num-badge solid">{dnd.active.payload.length}</span>{/if}
  </div>
{/if}

<style>
  .ghost {
    position: fixed;
    top: 0;
    left: 0;
    z-index: 900;
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 280px;
    padding: 7px 11px;
    border-radius: var(--radius-md);
    background: var(--surface);
    border: 1px solid var(--accent-soft-line);
    box-shadow: var(--shadow-pop);
    color: var(--text);
    pointer-events: none;
    font-size: 12px;
    transition: border-color var(--dur-fast);
  }

  .ghost.ok {
    border-color: var(--accent);
  }

  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  :global(body.is-dragging),
  :global(body.is-dragging *) {
    cursor: grabbing !important;
    user-select: none !important;
  }

  :global([data-drop]) {
    transition:
      outline-color var(--dur-fast),
      background-color var(--dur-fast);
  }

  :global(body.is-dragging [data-drop]) {
    outline: 1.5px dashed var(--accent-soft-line);
    outline-offset: 2px;
  }

  :global(body.is-dragging [data-drop]:hover) {
    outline-color: var(--accent);
    background-color: var(--selected);
  }
</style>
