<script lang="ts">
  import type { Snippet } from "svelte";

  let { label, hint, children, wide = false }: { label: string; hint?: string; children: Snippet; wide?: boolean } =
    $props();
</script>

<div class="row" class:wide>
  <div class="label">
    <div>{label}</div>
    {#if hint}<div class="hint">{hint}</div>{/if}
  </div>
  <div class="control">{@render children()}</div>
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 14px 0;
    border-bottom: 1px solid var(--line);
  }

  .row.wide {
    flex-direction: column;
    align-items: stretch;
    gap: 12px;
  }

  .label {
    flex: 1;
    min-width: 0;
    color: var(--text);
  }

  .hint {
    margin-top: 2px;
    font-size: 0.92em;
    color: var(--text-faint);
  }

  .control {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .row:not(.wide) .control {
    justify-content: flex-end;
  }
</style>
