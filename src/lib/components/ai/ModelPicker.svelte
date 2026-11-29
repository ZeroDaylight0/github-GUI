<script lang="ts">
  import type { AiModel } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import Icon from "../Icon.svelte";

  let {
    models,
    value,
    loading = false,
    onchange,
    onrefresh,
    compact = false,
  }: {
    models: AiModel[];
    value: string;
    loading?: boolean;
    onchange: (id: string) => void;
    onrefresh?: () => void;
    compact?: boolean;
  } = $props();

  const t = $derived(i18n.t.hub);
  const listId = `models-${Math.random().toString(36).slice(2, 8)}`;
  let open = $state(false);
  let query = $state("");
  let active = $state(0);
  let input: HTMLInputElement | undefined = $state();

  const current = $derived(models.find((m) => m.id === value));
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = q ? models.filter((m) => m.id.toLowerCase().includes(q) || m.name.toLowerCase().includes(q)) : models;
    return list.slice(0, 300);
  });
  // A model typed by hand that the list does not have can still be used.
  const typed = $derived(query.trim() && !models.some((m) => m.id === query.trim()) ? query.trim() : null);

  function show() {
    open = true;
    query = "";
    active = Math.max(0, shown.findIndex((m) => m.id === value));
  }

  function pick(id: string) {
    onchange(id);
    open = false;
    query = "";
    input?.blur();
  }

  function key(e: KeyboardEvent) {
    const n = shown.length + (typed ? 1 : 0);
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (!open) show();
      else active = (active + 1) % Math.max(1, n);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      active = (active - 1 + n) % Math.max(1, n);
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (active < shown.length && shown[active]) pick(shown[active].id);
      else if (typed) pick(typed);
    } else if (e.key === "Escape" && open) {
      e.stopPropagation();
      open = false;
    }
  }

  const ctx = (n: number | null) => (n ? (n >= 1_000_000 ? `${(n / 1_000_000).toFixed(n % 1_000_000 ? 1 : 0)}M` : `${Math.round(n / 1000)}k`) : "");
</script>

<div class="picker" class:compact>
  <div class="field">
    <input
      bind:this={input}
      class="input mono"
      role="combobox"
      aria-expanded={open}
      aria-controls={listId}
      aria-autocomplete="list"
      aria-label={t.aiModel}
      placeholder={open ? t.aiModelSearch : current?.name || value || t.aiModelChoose}
      value={open ? query : current?.name && current.name !== current.id ? `${current.name}` : value}
      oninput={(e) => ((query = e.currentTarget.value), (active = 0), (open = true))}
      onfocus={show}
      onblur={() => setTimeout(() => (open = false), 120)}
      onkeydown={key}
    />
    <span class="chev"><Icon name="chevronDown" size={12} /></span>
  </div>
  {#if onrefresh}
    <button class="btn icon small" aria-label={t.aiModelsRefresh} onclick={onrefresh} disabled={loading}>
      {#if loading}<span class="spinner"></span>{:else}<Icon name="sync" size={13} />{/if}
    </button>
  {/if}
  {#if open}
    <ul class="list" id={listId} role="listbox" aria-label={t.aiModel}>
      {#each shown as m, i (m.id)}
        <li role="option" aria-selected={m.id === value} class:active={i === active} class:chosen={m.id === value}>
          <button tabindex="-1" onpointerdown={(e) => (e.preventDefault(), pick(m.id))} onpointerenter={() => (active = i)}>
            <span class="name">{m.name}</span>
            {#if m.name !== m.id}<span class="id mono">{m.id}</span>{/if}
            {#if m.context}<span class="ctx">{ctx(m.context)}</span>{/if}
            {#if m.id === value}<Icon name="check" size={12} />{/if}
          </button>
        </li>
      {/each}
      {#if typed}
        <li role="option" aria-selected="false" class:active={active === shown.length}>
          <button tabindex="-1" onpointerdown={(e) => (e.preventDefault(), pick(typed))}>
            <span class="name">{fmt(t.aiModelUseTyped, { id: typed })}</span>
          </button>
        </li>
      {/if}
      {#if !shown.length && !typed}
        <li class="empty">{loading ? t.loading : t.aiModelsNone}</li>
      {/if}
    </ul>
  {/if}
</div>

<style>
  .picker {
    position: relative;
    display: flex;
    gap: 6px;
    width: 100%;
  }

  .field {
    position: relative;
    flex: 1;
    min-width: 0;
  }

  .field .input {
    width: 100%;
    padding-right: 26px;
    text-overflow: ellipsis;
  }

  .compact .input {
    height: 28px;
    font-size: 12px;
  }

  .chev {
    position: absolute;
    right: 9px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--text-faint);
    pointer-events: none;
    display: flex;
  }

  .list {
    position: absolute;
    z-index: 30;
    top: calc(100% + 4px);
    left: 0;
    right: 0;
    max-height: 300px;
    overflow: auto;
    margin: 0;
    padding: 4px;
    list-style: none;
    border-radius: var(--radius-md);
    border: 1px solid var(--line-strong, var(--line));
    background: var(--surface-raised, var(--surface));
    box-shadow: var(--shadow-lg, 0 10px 30px rgb(0 0 0 / 0.3));
  }

  .list button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
    text-align: left;
    font-size: 12.5px;
  }

  .active button {
    background: var(--surface-2);
    color: var(--text);
  }

  .chosen button {
    color: var(--accent-text);
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .id,
  .ctx {
    font-size: 11px;
    color: var(--text-faint);
    white-space: nowrap;
  }

  .id {
    max-width: 45%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .empty {
    padding: 10px;
    color: var(--text-faint);
    font-size: 12px;
  }
</style>
