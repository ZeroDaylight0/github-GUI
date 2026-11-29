<script lang="ts" module>
  import type { CloneOptions } from "$lib/api";

  export interface CloneChoice {
    partial: boolean;
    treeless: boolean;
    shallow: boolean;
    depth: number;
    sparse: boolean;
    singleBranch: boolean;
  }

  export function emptyChoice(): CloneChoice {
    return { partial: false, treeless: false, shallow: false, depth: 1, sparse: false, singleBranch: false };
  }

  /** `undefined` for a plain clone, so the backend runs exactly `git clone`. */
  export function toOptions(c: CloneChoice): CloneOptions | undefined {
    const o: CloneOptions = {};
    if (c.partial) o.filter = c.treeless ? "tree:0" : "blob:none";
    if (c.shallow) o.depth = Math.max(1, Math.floor(c.depth) || 1);
    if (c.sparse) o.sparse = true;
    if (c.singleBranch) o.singleBranch = true;
    return Object.keys(o).length ? o : undefined;
  }
</script>

<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte";
  import { tip } from "$lib/tooltip";
  import Icon from "./Icon.svelte";

  let { value = $bindable(), disabled = false }: { value: CloneChoice; disabled?: boolean } = $props();
  const t = $derived(i18n.t.hub);
  const count = $derived([value.partial, value.shallow, value.sparse, value.singleBranch].filter(Boolean).length);
</script>

<details class="opts">
  <summary><span class="chev"><Icon name="chevronRight" size={12} /></span>{t.cloneOptions}{#if count}<span class="n">{count}</span>{/if}</summary>
  <p class="hint">{t.cloneOptionsHint}</p>
  <label class="check-row" use:tip={t.clonePartialHint}><input type="checkbox" bind:checked={value.partial} {disabled} />{t.clonePartial}</label>
  {#if value.partial}
    <label class="check-row sub" use:tip={t.cloneTreelessHint}><input type="checkbox" bind:checked={value.treeless} {disabled} />{t.cloneTreeless}</label>
  {/if}
  <div class="line">
    <label class="check-row"><input type="checkbox" bind:checked={value.shallow} {disabled} />{t.cloneShallow}</label>
    {#if value.shallow}
      <input class="input depth" type="number" min="1" max="100000" bind:value={value.depth} aria-label={t.cloneDepth} {disabled} />
    {/if}
  </div>
  <label class="check-row" use:tip={t.cloneSparseHint}><input type="checkbox" bind:checked={value.sparse} {disabled} />{t.cloneSparse}</label>
  <label class="check-row"><input type="checkbox" bind:checked={value.singleBranch} {disabled} />{t.cloneSingleBranch}</label>
</details>

<style>
  .opts {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12.5px;
    color: var(--text-2);
  }

  summary {
    cursor: pointer;
    color: var(--text-muted);
    user-select: none;
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .n {
    min-width: 16px;
    padding: 0 5px;
    border-radius: 8px;
    background: var(--accent-soft, var(--surface-2));
    color: var(--accent-text);
    font-size: 11px;
    text-align: center;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  .chev {
    display: inline-flex;
    transition: transform var(--dur-fast, 0.15s);
  }

  .opts[open] .chev {
    transform: rotate(90deg);
  }

  .opts[open] summary {
    margin-bottom: 4px;
  }

  .hint {
    margin: 0 0 2px;
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .check-row {
    display: flex;
    align-items: center;
    gap: 7px;
  }

  .sub {
    padding-left: 22px;
  }

  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 26px;
  }

  .depth {
    width: 90px;
    height: 26px;
    font-size: 12px;
  }
</style>
