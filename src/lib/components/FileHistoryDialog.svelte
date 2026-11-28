<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type BlameLine, type Diff, type FileCommit } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { timeAgo } from "$lib/time";
  import Icon from "./Icon.svelte";

  let { file, onclose }: { file: string; onclose: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let tab = $state<"history" | "blame">("history");
  let commits = $state<FileCommit[]>([]);
  let blame = $state<BlameLine[]>([]);
  let picked = $state<FileCommit | null>(null);
  let diff = $state<Diff | null>(null);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      commits = await api.fileHistory(project.repo!.path, file);
      if (commits[0]) pick(commits[0]);
    } catch (e) {
      error = String(e);
    }
  });

  async function pick(c: FileCommit) {
    picked = c;
    diff = await api.commitDiff(project.repo!.path, c.oid, c.path).catch(() => null);
  }

  async function showBlame() {
    tab = "blame";
    if (blame.length) return;
    try {
      blame = await api.fileBlame(project.repo!.path, file);
    } catch (e) {
      error = String(e);
    }
  }

  const lines = $derived(diff && !diff.binary ? diff.text.split("\n").filter((l) => !/^(diff |index |--- |\+\+\+ )/.test(l)) : []);
  const kind = (l: string) => (l.startsWith("@@") ? "hunk" : l.startsWith("+") ? "add" : l.startsWith("-") ? "del" : "ctx");

  // Each commit in the blame gets a stable color so runs of lines from one commit read as a block.
  const hues = [265, 345, 150, 40, 200, 300, 15, 95];
  const colorFor = (oid: string) => `hsl(${hues[parseInt(oid.slice(0, 6), 16) % hues.length]} 60% 55% / 0.9)`;
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog fh" role="dialog" aria-modal="true" aria-label={file} transition:scale={{ start: 0.98, duration: 160 }}>
    <div class="head">
      <span class="path mono">{file}</span>
      <div class="seg" role="tablist">
        <button role="tab" aria-selected={tab === "history"} class:on={tab === "history"} onclick={() => (tab = "history")}><Icon name="history" size={12} />{t.fileHistory}</button>
        <button role="tab" aria-selected={tab === "blame"} class:on={tab === "blame"} onclick={showBlame}><Icon name="user" size={12} />{t.blame}</button>
      </div>
      <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={onclose}><Icon name="close" size={13} /></button>
    </div>
    {#if error}<div class="error-box">{error}</div>{/if}

    {#if tab === "history"}
      <div class="split">
        <div class="list">
          {#each commits as c (c.oid)}
            <button class="row" class:on={picked?.oid === c.oid} onclick={() => pick(c)}>
              <span class="subj">{c.subject}</span>
              <span class="meta"><span class="mono">{c.oid.slice(0, 7)}</span> · {c.author} · {timeAgo(c.time)}</span>
              {#if c.path !== file}<span class="meta mono renamed">{t.renamedFrom} {c.path}</span>{/if}
            </button>
          {:else}
            <div class="empty">{t.noFileHistory}</div>
          {/each}
        </div>
        <div class="diff mono">
          {#each lines as l, i (i)}<div class="ln {kind(l)}">{l || " "}</div>{/each}
        </div>
      </div>
    {:else}
      <div class="blame mono">
        {#each blame as b, i (i)}
          {@const first = i === 0 || blame[i - 1].oid !== b.oid}
          <div class="bl" class:first>
            <span class="bar" style:background={colorFor(b.oid)}></span>
            <span class="who">{#if first}<b>{b.author}</b> · {timeAgo(b.time)}<br /><span class="sum">{b.summary}</span>{/if}</span>
            <span class="no">{b.line}</span>
            <span class="code">{b.text || " "}</span>
          </div>
        {:else}
          <div class="empty"><span class="spinner"></span></div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .fh {
    width: min(1100px, 100%);
    height: min(760px, calc(100vh - 80px));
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

  .seg {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .seg button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
  }

  .seg button.on {
    background: var(--surface);
    color: var(--text);
  }

  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 320px minmax(0, 1fr);
    gap: 10px;
  }

  .list,
  .diff,
  .blame {
    min-height: 0;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .blame {
    flex: 1;
    font-size: 12px;
    user-select: text;
  }

  .row {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 100%;
    padding: 9px 12px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: transparent;
    text-align: left;
    color: var(--text-2);
  }

  .row:hover {
    background: var(--surface-2);
  }

  .row.on {
    background: var(--selected);
    color: var(--text);
  }

  .subj {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .renamed {
    color: var(--warning);
  }

  .diff {
    padding: 6px 0;
    font-size: 12px;
    line-height: 1.55;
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
  }

  .bl {
    display: grid;
    grid-template-columns: 3px 240px 44px minmax(0, 1fr);
    align-items: start;
    line-height: 1.6;
  }

  .bl.first {
    border-top: 1px solid var(--line);
  }

  .bar {
    align-self: stretch;
  }

  .who {
    padding: 0 10px;
    font-family: var(--font-sans);
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .sum {
    color: var(--text-faint);
  }

  .no {
    padding-right: 10px;
    text-align: right;
    color: var(--text-faint);
    user-select: none;
  }

  .code {
    white-space: pre;
  }

  .empty {
    padding: 20px;
    color: var(--text-faint);
    font-family: var(--font-sans);
  }
</style>
