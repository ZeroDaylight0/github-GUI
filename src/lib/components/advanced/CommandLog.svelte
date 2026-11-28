<script lang="ts">
  import { onMount, tick } from "svelte";
  import { i18n } from "$lib/i18n/index.svelte";
  import { cmdlog } from "$lib/stores/cmdlog.svelte";
  import Icon from "../Icon.svelte";

  let { full = false, onexpand }: { full?: boolean; onexpand?: () => void } = $props();

  const t = $derived(i18n.t.advanced);
  let box: HTMLDivElement | undefined = $state();

  const shown = $derived(full ? cmdlog.entries : cmdlog.entries.slice(-3));

  onMount(() => {
    cmdlog.init();
  });

  // Stay scrolled to the newest command.
  $effect(() => {
    void shown.length;
    tick().then(() => box && (box.scrollTop = box.scrollHeight));
  });

  const time = (ms: number) => new Date(ms).toLocaleTimeString(i18n.locale, { hour: "2-digit", minute: "2-digit", second: "2-digit" });
</script>

<section class="log" class:full aria-label={t.commandLog}>
  <div class="head">
    <span class="title">{t.commandLog}</span>
    {#if full}
      <span class="hint">{t.logHint}</span>
      <span class="grow"></span>
      <button class="link" onclick={() => cmdlog.clear()}>{t.clearLog}</button>
    {:else}
      <span class="grow"></span>
      <button class="link" onclick={onexpand}><Icon name="terminal" size={13} />{t.expandLog}</button>
    {/if}
  </div>
  <div class="lines mono" bind:this={box}>
    {#each shown as e (e.id)}
      <div class="line" class:bad={!e.ok}>
        {#if full}<span class="when">{time(e.at)}</span>{/if}
        <span class="prompt">$</span>
        <span class="cmd">{e.command}</span>
        <span class="ms">{e.millis} ms</span>
      </div>
      {#if full && e.error}
        <div class="err">{e.error}</div>
      {/if}
    {:else}
      <div class="line empty">{t.noCommands}</div>
    {/each}
  </div>
</section>

<style>
  .log {
    flex: none;
    border-top: 1px solid var(--line);
    background: var(--bg-sunken);
    padding: 8px 14px 10px;
  }

  .log.full {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    padding: 12px 16px;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 4px;
  }

  .title {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .hint {
    font-size: 12px;
    color: var(--text-faint);
  }

  .grow {
    flex: 1;
  }

  .link {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-faint);
    font-size: 12px;
  }

  .link:hover {
    color: var(--accent-text);
  }

  .lines {
    font-size: 11.5px;
    line-height: 19px;
    overflow: auto;
    user-select: text;
  }

  .full .lines {
    flex: 1;
    font-size: 12px;
    line-height: 22px;
  }

  .line {
    display: flex;
    gap: 8px;
    white-space: nowrap;
    color: var(--text-2);
  }

  .when {
    color: var(--text-faint);
  }

  .prompt {
    color: var(--text-faint);
  }

  .cmd {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ms {
    color: var(--success);
    margin-left: auto;
    padding-left: 12px;
  }

  .line.bad .ms,
  .line.bad .cmd {
    color: var(--danger-text);
  }

  .err {
    margin: 0 0 4px 26px;
    white-space: pre-wrap;
    color: var(--danger-text);
    opacity: 0.85;
  }

  .empty {
    color: var(--text-faint);
  }
</style>
