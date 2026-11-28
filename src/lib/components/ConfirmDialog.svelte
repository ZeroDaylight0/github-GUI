<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { i18n } from "$lib/i18n/index.svelte";

  let {
    title,
    text,
    confirm,
    danger = false,
    onconfirm,
    onclose,
  }: { title: string; text: string; confirm: string; danger?: boolean; onconfirm: () => void; onclose: () => void } = $props();
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 120 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog small" role="alertdialog" aria-modal="true" aria-labelledby="cf-title" transition:scale={{ start: 0.97, duration: 140 }}>
    <h2 id="cf-title">{title}</h2>
    <p class="muted">{text}</p>
    <div class="dialog-actions">
      <button class="btn" onclick={onclose}>{i18n.t.common.cancel}</button>
      <!-- svelte-ignore a11y_autofocus -->
      <button class="btn" class:danger class:primary={!danger} autofocus onclick={() => (onconfirm(), onclose())}>{confirm}</button>
    </div>
  </div>
</div>

<style>
  .small {
    width: min(420px, 100%);
  }
</style>
