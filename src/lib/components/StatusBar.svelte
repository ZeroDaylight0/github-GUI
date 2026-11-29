<script lang="ts">
  import { onMount } from "svelte";
  import { api, isDemo, type GitBinary } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";

  const t = $derived(i18n.t.statusbar);
  let git = $state<GitBinary | null | undefined>(undefined);

  onMount(async () => {
    git = await api.gitInfo();
  });

  const branch = $derived(project.status?.branch);
</script>

<footer class="bar">
  {#if git !== undefined}
    <span class="item">
      <span class="dot" class:bad={!git}></span>
      {git ? fmt(git.source === "system" ? t.gitSystem : t.gitBundled, { version: git.version }) : t.noGit}
    </span>
  {/if}
  {#if branch && project.repo?.isRepo}
    <span class="mono">↑{branch.ahead} ↓{branch.behind}</span>
  {/if}
  <span class="grow"></span>
  {#if project.progress}
    <span class="progress" role="status" aria-live="polite">
      {#if project.progress.percent !== null}<span class="meter"><span style:width="{project.progress.percent}%"></span></span>{/if}
      <span class="ptext">{project.progress.text}</span>
    </span>
  {/if}
  {#if isDemo}
    <span class="demo">{i18n.t.hub.demoNote}</span>
  {/if}
  {#if project.repo?.isRepo}
    <span>{t.watching}</span>
  {/if}
</footer>

<style>
  .progress {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
    max-width: 46%;
    color: var(--text-muted);
  }

  .ptext {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meter {
    flex: none;
    width: 90px;
    height: 4px;
    border-radius: 999px;
    background: var(--surface-2);
    overflow: hidden;
  }

  .meter span {
    display: block;
    height: 100%;
    background: var(--accent);
    transition: width 120ms linear;
  }

  .demo {
    padding: 1px 8px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-weight: 600;
  }

  .bar {
    height: var(--statusbar-h);
    flex: none;
    display: flex;
    align-items: center;
    gap: 18px;
    padding: 0 14px;
    border-top: 1px solid var(--line);
    background: var(--bg-sunken);
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .item {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--success);
  }

  .dot.bad {
    background: var(--danger);
  }

  .grow {
    flex: 1;
  }
</style>
