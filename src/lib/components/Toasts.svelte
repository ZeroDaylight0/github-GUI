<script lang="ts">
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { toasts } from "$lib/stores/toasts.svelte";
  import Icon from "./Icon.svelte";

  let expanded = $state<number | null>(null);
</script>

<div class="stack" aria-live="polite">
  {#each toasts.list as t (t.id)}
    <div class="toast {t.kind}" role={t.kind === "error" ? "alert" : "status"} in:fly={{ x: 24, duration: 220 }} out:fly={{ x: 24, duration: 160 }} animate:flip={{ duration: 200 }}>
      <span class="ico"><Icon name={t.kind === "ok" ? "check" : t.kind === "error" ? "warning" : "info"} size={15} stroke={2} /></span>
      <div class="body">
        <div class="title">{t.title}</div>
        {#if t.text}
          <button class="text" class:open={expanded === t.id} onclick={() => (expanded = expanded === t.id ? null : t.id)}>{t.text}</button>
        {/if}
        {#if t.action}
          <button class="act" onclick={() => (t.action!.run(), toasts.dismiss(t.id))}>{t.action.label}</button>
        {/if}
      </div>
      <button class="x" aria-label="×" onclick={() => toasts.dismiss(t.id)}><Icon name="close" size={12} /></button>
    </div>
  {/each}
</div>

<style>
  .stack {
    position: fixed;
    right: 16px;
    bottom: calc(var(--statusbar-h) + 12px);
    z-index: 700;
    display: flex;
    flex-direction: column;
    gap: 8px;
    width: min(380px, calc(100vw - 32px));
    pointer-events: none;
  }

  .toast {
    pointer-events: auto;
    display: flex;
    align-items: flex-start;
    gap: 10px;
    padding: 12px 12px 12px 14px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    border: 1px solid var(--line-strong);
    box-shadow: var(--shadow-pop);
  }

  .ico {
    width: 24px;
    height: 24px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .ok .ico {
    background: var(--success-soft);
    color: var(--success);
  }

  .error {
    border-color: var(--danger);
  }

  .error .ico {
    background: var(--danger-soft);
    color: var(--danger-text);
  }

  .body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding-top: 2px;
  }

  .title {
    font-weight: 600;
  }

  .text {
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-muted);
    text-align: left;
    white-space: pre-wrap;
    font-size: 12px;
    user-select: text;
    cursor: default;
  }

  .text.open {
    display: block;
    max-height: 240px;
    overflow: auto;
  }

  .act {
    align-self: flex-start;
    margin-top: 4px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font-weight: 600;
  }

  .x {
    display: flex;
    padding: 4px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-faint);
  }

  .x:hover {
    color: var(--text);
    background: var(--surface-2);
  }
</style>
