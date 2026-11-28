<script lang="ts">
  import { onMount } from "svelte";
  import { api, isTauri, type GitBinary } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";

  const t = $derived(i18n.t.statusbar);
  let git = $state<GitBinary | null | undefined>(undefined);

  onMount(async () => {
    git = isTauri || import.meta.env.DEV ? await api.gitInfo() : null;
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
  {#if project.repo?.isRepo}
    <span>{t.watching}</span>
  {/if}
</footer>

<style>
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
