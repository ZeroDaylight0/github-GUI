<script lang="ts">
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { i18n } from "$lib/i18n/index.svelte";
  import Icon from "./Icon.svelte";

  let expanded = $state<number | null>(null);
  let copiedId = $state<number | null>(null);
  const c = $derived(i18n.t.common);

  function toggle(id: number) {
    expanded = expanded === id ? null : id;
    // An opened message stays until it is closed by hand.
    if (expanded === id) toasts.pause(id);
  }

  function leave(id: number) {
    if (expanded !== id) toasts.resume(id);
  }

  async function copy(id: number, text: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedId = id;
      setTimeout(() => copiedId === id && (copiedId = null), 1500);
    } catch {
      /* clipboard can be unavailable; the text is still selectable */
    }
  }
</script>

<div class="stack" aria-live="polite">
  {#each toasts.list as t (t.id)}
    <div
      class="toast {t.kind}"
      role={t.kind === "error" ? "alert" : "status"}
      onpointerenter={() => toasts.pause(t.id)}
      onpointerleave={() => leave(t.id)}
      onfocusin={() => toasts.pause(t.id)}
      onfocusout={() => leave(t.id)}
      in:fly={{ x: 24, duration: 220 }}
      out:fly={{ x: 24, duration: 160 }}
      animate:flip={{ duration: 200 }}
    >
      <span class="ico"><Icon name={t.kind === "ok" ? "check" : t.kind === "error" ? "warning" : "info"} size={15} stroke={2} /></span>
      <div class="body">
        <div class="title">{t.title}</div>
        {#if t.text}
          <button class="text" class:open={expanded === t.id} aria-expanded={expanded === t.id} onclick={() => toggle(t.id)}>{t.text}</button>
        {/if}
        {#if t.action || (t.kind === "error" && t.text)}
          <div class="acts">
            {#if t.action}
              <button class="act" onclick={() => (t.action!.run(), toasts.dismiss(t.id))}>{t.action.label}</button>
            {/if}
            {#if t.kind === "error" && t.text}
              <button class="act quiet" onclick={() => copy(t.id, `${t.title}\n${t.text}`)}>
                <Icon name={copiedId === t.id ? "check" : "copy"} size={12} />{copiedId === t.id ? c.copied : c.copy}
              </button>
            {/if}
          </div>
        {/if}
      </div>
      <button class="x" aria-label={c.close} title={c.close} onclick={() => toasts.dismiss(t.id)}><Icon name="close" size={12} /></button>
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

  .acts {
    display: flex;
    align-items: center;
    gap: 14px;
    margin-top: 4px;
  }

  .act {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font-weight: 600;
  }

  .act.quiet {
    color: var(--text-muted);
    font-weight: 500;
  }

  .act.quiet:hover {
    color: var(--text);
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
