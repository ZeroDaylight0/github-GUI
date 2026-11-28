<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type Diff, type FileChange } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import Icon from "./Icon.svelte";

  let { change, onclose, ondiscard }: { change: FileChange; onclose: () => void; ondiscard: (c: FileChange) => void } = $props();
  const t = $derived(i18n.t.hub);

  let diff = $state<Diff | null>(null);
  let error = $state<string | null>(null);

  async function load(full = false) {
    try {
      diff = await api.worktreeDiff(project.repo!.path, change.path, change.kind === "untracked", full);
    } catch (e) {
      error = String(e);
    }
  }

  onMount(() => load());

  const lines = $derived(
    diff && !diff.binary ? diff.text.split("\n").filter((l) => !/^(diff |index |--- |\+\+\+ |new file mode|deleted file mode)/.test(l)) : [],
  );
  const kind = (l: string) => (l.startsWith("@@") ? "hunk" : l.startsWith("+") ? "add" : l.startsWith("-") ? "del" : "ctx");
  const stats = $derived({
    add: lines.filter((l) => l.startsWith("+")).length,
    del: lines.filter((l) => l.startsWith("-")).length,
  });
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog diff-dialog" role="dialog" aria-modal="true" aria-label={change.path} transition:scale={{ start: 0.98, duration: 160 }}>
    <div class="head">
      <span class="path mono">{change.path}</span>
      <span class="mono add">+{stats.add}</span>
      <span class="mono del">−{stats.del}</span>
      <button class="btn small danger" onclick={() => ondiscard(change)}><Icon name="undo" size={12} />{t.discard}</button>
      <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={onclose}><Icon name="close" size={13} /></button>
    </div>
    <div class="body mono">
      {#if error}
        <div class="error-box">{error}</div>
      {:else if !diff}
        <span class="spinner"></span>
      {:else if diff.binary}
        <div class="note">{i18n.t.advanced.binary}</div>
      {:else}
        {#each lines as l, i (i)}<div class="ln {kind(l)}">{l || " "}</div>{/each}
        {#if diff.truncated}
          <div class="note">{i18n.t.advanced.truncated} <button class="btn small" onclick={() => load(true)}>{i18n.t.advanced.showAnyway}</button></div>
        {/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .diff-dialog {
    width: min(980px, 100%);
    height: min(720px, calc(100vh - 80px));
    gap: 10px;
    padding: 14px;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .path {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }

  .add {
    color: var(--diff-add-text);
  }

  .del {
    color: var(--diff-del-text);
  }

  .body {
    flex: 1;
    min-height: 0;
    overflow: auto;
    font-size: 12px;
    line-height: 1.55;
    background: var(--bg-sunken);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    padding: 6px 0;
    user-select: text;
  }

  .ln {
    padding: 0 12px;
    white-space: pre;
  }

  .ln.add {
    background: var(--diff-add-bg);
    color: var(--diff-add-text);
  }

  .ln.del {
    background: var(--diff-del-bg);
    color: var(--diff-del-text);
  }

  .ln.hunk {
    color: var(--accent-text);
    padding-top: 6px;
  }

  .note {
    padding: 12px;
    color: var(--text-muted);
    font-family: var(--font-sans);
  }
</style>
