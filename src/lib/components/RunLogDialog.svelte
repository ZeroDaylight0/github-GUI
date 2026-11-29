<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type RunJob, type WorkflowRun } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "./Icon.svelte";

  let { run, onclose }: { run: WorkflowRun; onclose: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let jobs = $state<RunJob[]>([]);
  let job = $state<number | null>(null);
  let log = $state<string | null>(null);
  let error = $state<string | null>(null);
  let loadingLog = $state(false);
  let filter = $state("");
  let onlyErrors = $state(false);
  let box = $state<HTMLElement | null>(null);

  const path = $derived(project.repo?.path ?? "");

  onMount(async () => {
    try {
      jobs = await api.hostingRunJobs(path, run.id);
      const failed = jobs.find((j) => j.conclusion === "failure") ?? jobs[0];
      if (failed) await pick(failed.id);
    } catch (e) {
      error = String(e);
    }
  });

  async function pick(id: number) {
    job = id;
    log = null;
    loadingLog = true;
    try {
      log = await api.hostingJobLog(path, run.id, id);
      // Failures are at the end of a log: start there.
      requestAnimationFrame(() => box && (box.scrollTop = box.scrollHeight));
    } catch (e) {
      log = String(e);
    } finally {
      loadingLog = false;
    }
  }

  const isError = (l: string) => /##\[error\]|\berror\b|\bFAIL(ED)?\b|✕|panicked/i.test(l);

  const lines = $derived.by(() => {
    const all = (log ?? "").split("\n").map((text, i) => ({ n: i + 1, text, bad: isError(text) }));
    const q = filter.trim().toLowerCase();
    return all.filter((l) => (!onlyErrors || l.bad) && (!q || l.text.toLowerCase().includes(q)));
  });

  const icon = (j: RunJob) => (j.status !== "completed" ? "sync" : j.conclusion === "success" ? "check" : j.conclusion === "failure" ? "warning" : "close");
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog logs" role="dialog" aria-modal="true" aria-label={t.runLogs} transition:scale={{ start: 0.98, duration: 160 }}>
    <div class="head">
      <div class="title">
        <h2>{run.title}</h2>
        <div class="meta"><b>{run.name}</b> · <span class="mono">{run.branch}</span> · <span class="mono">{run.sha}</span></div>
      </div>
      <button class="btn small" onclick={() => openExternal(run.url)}><Icon name="external" size={12} />{t.openOnHost}</button>
      <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={onclose}><Icon name="close" size={13} /></button>
    </div>
    {#if error}
      <div class="error-box">{error}</div>
    {:else}
      <div class="split">
        <nav class="jobs" aria-label={t.runJobs}>
          {#each jobs as j (j.id)}
            <button class="job" class:on={job === j.id} onclick={() => pick(j.id)}>
              <span class="st {j.conclusion ?? 'running'}"><Icon name={icon(j)} size={13} stroke={2} /></span>
              <span class="jn">{j.name}</span>
            </button>
          {:else}
            <span class="spinner"></span>
          {/each}
        </nav>
        <div class="pane">
          <div class="tools">
            <input class="input" placeholder={t.logFilter} bind:value={filter} aria-label={t.logFilter} />
            <label class="only"><input type="checkbox" bind:checked={onlyErrors} />{t.logOnlyErrors}</label>
          </div>
          <div class="log mono" bind:this={box} role="log">
            {#if loadingLog}
              <span class="spinner"></span>
            {:else if log !== null}
              {#each lines as l (l.n)}
                <div class="ll" class:bad={l.bad}><span class="n">{l.n}</span><span class="tx">{l.text || " "}</span></div>
              {:else}
                <div class="note">{t.logEmpty}</div>
              {/each}
            {/if}
          </div>
        </div>
      </div>
    {/if}
  </div>
</div>

<style>
  .logs {
    width: min(1120px, 100%);
    height: min(780px, calc(100vh - 60px));
    padding: 16px;
  }
  .head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .title {
    flex: 1;
    min-width: 0;
  }
  h2 {
    font-size: 16px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    color: var(--text-faint);
    font-size: 12px;
    margin-top: 4px;
  }
  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 240px 1fr;
    gap: 12px;
  }
  .jobs {
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: auto;
    border-right: 1px solid var(--line);
    padding-right: 8px;
  }
  .job {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 8px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    text-align: left;
  }
  .job:hover {
    background: var(--surface-2);
  }
  .job.on {
    background: var(--surface-2);
    color: var(--text);
  }
  .jn {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .st {
    display: grid;
    place-items: center;
    color: var(--text-faint);
  }
  .st.success {
    color: var(--success);
  }
  .st.failure {
    color: var(--danger);
  }
  .pane {
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .tools {
    display: flex;
    gap: 10px;
    align-items: center;
  }
  .tools .input {
    flex: 1;
  }
  .only {
    display: inline-flex;
    gap: 6px;
    align-items: center;
    color: var(--text-muted);
    font-size: 12px;
    white-space: nowrap;
  }
  .log {
    flex: 1;
    min-height: 0;
    overflow: auto;
    background: var(--bg-sunken);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    padding: 6px 0;
    font-size: 12px;
    line-height: 1.55;
  }
  .ll {
    display: flex;
    gap: 12px;
    padding: 0 10px;
    white-space: pre;
  }
  .ll.bad {
    background: color-mix(in srgb, var(--danger) 14%, transparent);
  }
  .n {
    flex: none;
    width: 44px;
    text-align: right;
    color: var(--text-faint);
    user-select: none;
  }
  .note {
    padding: 12px;
    color: var(--text-faint);
  }
</style>
