<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { safety } from "$lib/stores/safety.svelte";
  import Icon from "../Icon.svelte";

  const s = $derived(i18n.t.stage);
  const p = $derived(safety.pending?.preview);
  const answer = (ok: boolean) => safety.pending?.answer(ok);
</script>

<svelte:window onkeydown={(e) => p && e.key === "Escape" && answer(false)} />

{#snippet list(title: string, items: string[], danger = false)}
  {#if items.length}
    <div class="group" class:danger>
      <h3>{title} <span class="num-badge">{items.length}</span></h3>
      <ul class="mono">
        {#each items.slice(0, 12) as item, i (i)}<li>{item}</li>{/each}
        {#if items.length > 12}<li>…</li>{/if}
      </ul>
    </div>
  {/if}
{/snippet}

{#if p}
  <div class="backdrop" transition:fade={{ duration: 120 }} onpointerdown={(e) => e.target === e.currentTarget && answer(false)} role="presentation">
    <div class="dialog safety" role="alertdialog" aria-modal="true" aria-labelledby="sf-title" transition:scale={{ start: 0.97, duration: 140 }}>
      <h2 id="sf-title"><Icon name="warning" size={18} />{s.ask[p.operation]}</h2>
      <div class="scroll">
        {@render list(p.operation === "forcePush" ? s.lostOnServer : s.lost, p.lost.map((c) => `${c.oid}  ${c.subject}`), true)}
        {@render list(s.atRisk, p.atRisk, true)}
        {@render list(s.conflicts, p.conflicts, true)}
        {#if p.rewritten}<p>{fmt(s.rewritten, { n: p.rewritten })}</p>{/if}
        {#if p.operation !== "forcePush"}
          {@render list(s.incoming, p.incoming.map((c) => `${c.oid}  ${c.subject}`))}
        {/if}
      </div>
      <p class="muted"><Icon name="shield" size={13} /> {s.willSave}</p>
      <div class="dialog-actions">
        <!-- svelte-ignore a11y_autofocus -->
        <button class="btn" autofocus onclick={() => answer(false)}>{i18n.t.common.cancel}</button>
        <button class="btn danger" onclick={() => answer(true)}>{s.proceed}</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    z-index: 600;
  }

  .safety {
    width: min(560px, 100%);
  }

  h2 {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .scroll {
    display: flex;
    flex-direction: column;
    gap: 10px;
    overflow: auto;
    max-height: 46vh;
    user-select: text;
  }

  .group {
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .group.danger {
    border-color: color-mix(in srgb, var(--danger) 45%, var(--line));
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 0 6px;
    font-size: 12.5px;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 12px;
    color: var(--text-2);
  }

  li {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  p {
    margin: 0;
    font-size: 12.5px;
  }
</style>
