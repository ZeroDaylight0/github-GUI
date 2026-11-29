<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  /**
   * A scrolling list that renders only the rows in view (plus a margin), so 400 000
   * files or a million commits scroll as smoothly as 40. Rows must share one height;
   * it is measured from the first rendered row, so density settings just work.
   */
  let {
    items,
    key,
    row,
    empty,
    class: cls = "",
    overscan = 12,
    estimate = 32,
    onnearend,
    label,
  }: {
    items: T[];
    key: (item: T, index: number) => string | number;
    row: Snippet<[T, number]>;
    empty?: Snippet;
    class?: string;
    overscan?: number;
    /** Row height until the first row is measured. */
    estimate?: number;
    /** Called when the view gets within a screen of the end (load the next page). */
    onnearend?: () => void;
    label?: string;
  } = $props();

  let viewport = $state<HTMLDivElement | null>(null);
  let top = $state(0);
  let height = $state(0);
  let rowHeight = $state(0);
  const h = $derived(rowHeight || estimate);

  const start = $derived(Math.max(0, Math.floor(top / h) - overscan));
  const end = $derived(Math.min(items.length, Math.ceil((top + height) / h) + overscan));
  const slice = $derived(items.slice(start, end));

  $effect(() => {
    if (!viewport) return;
    const ro = new ResizeObserver(() => (height = viewport!.clientHeight));
    ro.observe(viewport);
    height = viewport.clientHeight;
    return () => ro.disconnect();
  });

  // Measure a real row once rows exist (and again if density changes the height).
  $effect(() => {
    void slice.length;
    const first = viewport?.querySelector<HTMLElement>(".vr-window > .vr-row");
    if (first && first.offsetHeight && first.offsetHeight !== rowHeight) rowHeight = first.offsetHeight;
  });

  $effect(() => {
    if (onnearend && items.length && end >= items.length - Math.ceil(height / h)) onnearend();
  });

  // A shorter list (filter, collapse) must not leave the view scrolled past its end.
  $effect(() => {
    const max = Math.max(0, items.length * h - height);
    if (viewport && top > max) {
      viewport.scrollTop = max;
      top = max;
    }
  });

  /** Scrolls so that the row at `index` is visible. */
  export function reveal(index: number) {
    if (!viewport) return;
    const y = index * h;
    if (y < viewport.scrollTop) viewport.scrollTop = y;
    else if (y + h > viewport.scrollTop + height) viewport.scrollTop = y + h - height;
  }
</script>

<div class="vr {cls}" bind:this={viewport} onscroll={() => (top = viewport!.scrollTop)} role="list" aria-label={label}>
  {#if items.length === 0}
    {@render empty?.()}
  {:else}
    <div class="vr-inner" style:height="{items.length * h}px">
      <div class="vr-window" style:transform="translateY({start * h}px)">
        {#each slice as item, i (key(item, start + i))}
          <div class="vr-row" role="listitem">{@render row(item, start + i)}</div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .vr {
    overflow: auto;
    contain: strict;
    min-height: 0;
  }

  .vr-inner {
    position: relative;
  }

  .vr-window {
    position: absolute;
    inset: 0 0 auto 0;
    will-change: transform;
  }
</style>
