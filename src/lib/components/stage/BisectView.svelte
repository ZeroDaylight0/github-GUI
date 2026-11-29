<script lang="ts">
  import { api, type BisectMark, type BisectState, type Commit } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { timeAgo } from "$lib/time";
  import { tip } from "$lib/tooltip";
  import Icon from "../Icon.svelte";
  import "./stage.css";

  const s = $derived(i18n.t.stage);
  const path = $derived(project.repo!.path);

  let search = $state.raw<BisectState | null>(null);
  let history = $state.raw<Commit[]>([]);
  let bad = $state("HEAD");
  let good = $state("");
  let busy = $state(false);
  let command = $state(remembered());
  let running = $state<string | null>(null);
  let output = $state("");

  function remembered() {
    try {
      return localStorage.getItem("grafit.bisect.command") ?? "";
    } catch {
      return "";
    }
  }

  async function load() {
    try {
      search = await api.bisectState(path);
      if (!search.active) history = await api.repoLog(path, 200);
      if (!good) good = history[Math.min(history.length - 1, 10)]?.oid ?? "";
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    }
  }

  load();

  async function act(fn: () => Promise<BisectState | void>) {
    busy = true;
    try {
      const next = await fn();
      if (next) search = next;
      else await load();
      await project.refresh();
      project.revision++;
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    } finally {
      busy = false;
    }
  }

  const start = () => act(() => api.bisectStart(path, bad, good));
  const mark = (m: BisectMark) => act(() => api.bisectMark(path, m));
  const finish = () => act(() => api.bisectReset(path));

  /** Tests one commit after another until the search ends or the user stops it. */
  async function auto() {
    try {
      localStorage.setItem("grafit.bisect.command", command);
    } catch {
      /* remembering the command is a convenience */
    }
    const id = crypto.randomUUID();
    running = id;
    output = "";
    await act(async () => {
      while (running === id && search?.ready && search.culprits.length === 0) {
        const step = await api.bisectTest(path, command, id);
        if (running !== id) break;
        output = step.result.output;
        search = step.state;
        if (step.mark === null) {
          toasts.error(fmt(s.autoAborted, { code: step.result.code }), "");
          break;
        }
      }
      return search ?? undefined;
    });
    running = null;
  }

  function stop() {
    if (running) void api.commandCancel(running);
    running = null;
  }

  const current = $derived(search?.commits.find((c) => c.current));
  const short = (oid: string) => oid.slice(0, 7);
</script>

<div class="stage">
  <section class="card">
    <div class="row">
      <h2 class="grow"><Icon name="split" size={15} />{s.bisect}</h2>
      {#if search?.active}<button class="btn small" disabled={busy} onclick={finish}><Icon name="close" size={12} />{s.finish}</button>{/if}
    </div>
    <p class="hint">{s.bisectIntro}</p>

    {#if search && !search.active}
      <form class="row" onsubmit={(e) => (e.preventDefault(), start())}>
        <label class="label grow">
          {s.badCommit}
          <select class="input" bind:value={bad}>
            <option value="HEAD">{s.head}</option>
            {#each history as c (c.oid)}<option value={c.oid}>{short(c.oid)} {c.subject}</option>{/each}
          </select>
        </label>
        <label class="label grow">
          {s.goodCommit}
          <select class="input" bind:value={good}>
            {#each history as c (c.oid)}<option value={c.oid}>{short(c.oid)} {c.subject}</option>{/each}
          </select>
        </label>
        <button class="btn primary" disabled={busy || !good}>{s.start}</button>
      </form>
    {/if}
  </section>

  {#if search?.active}
    {#if search.culprits.length}
      <section class="card result">
        <h2><Icon name="check" size={15} />{search.culprits.length === 1 ? s.found : s.foundSeveral}</h2>
        {#each search.culprits as c (c.oid)}
          <div class="row">
            <span class="mono chip bad">{c.short}</span>
            <span class="grow">{c.subject}</span>
            <span class="hint">{c.author} · {timeAgo(c.time)}</span>
          </div>
        {/each}
      </section>
    {:else if current}
      <section class="card">
        <p class="hint">{s.testing}</p>
        <div class="row">
          <span class="mono chip accent">{current.short}</span>
          <strong class="grow">{current.subject}</strong>
          <span class="hint">{current.author} · {timeAgo(current.time)}</span>
        </div>
        <p class="hint">{fmt(s.remaining, { n: search.remaining, steps: search.steps })}</p>
        <div class="row">
          <button class="btn good" disabled={busy} onclick={() => mark("good")}><Icon name="check" size={13} />{s.works}</button>
          <button class="btn danger" disabled={busy} onclick={() => mark("bad")}><Icon name="warning" size={13} />{s.broken}</button>
          <button class="btn" disabled={busy} onclick={() => mark("skip")}>{s.skip}</button>
        </div>
      </section>

      <section class="card">
        <h2><Icon name="terminal" size={15} />{s.autoTitle}</h2>
        <p class="hint">{s.autoHint}</p>
        <form class="row" onsubmit={(e) => (e.preventDefault(), auto())}>
          <input class="input mono grow" aria-label={s.testCommand} placeholder="npm test" bind:value={command} />
          {#if running}
            <span class="spinner"></span>
            <button type="button" class="btn small" onclick={stop}><Icon name="stop" size={12} />{s.stop}</button>
          {:else}
            <button class="btn small primary" disabled={busy || !command.trim()}><Icon name="play" size={12} />{s.autoRun}</button>
          {/if}
        </form>
        {#if output}<pre aria-label={s.output}>{output}</pre>{/if}
      </section>
    {/if}

    <section class="card">
      <div class="strip" aria-hidden="true">
        {#each [...search.commits].reverse() as c (c.oid)}
          <span class="tick {c.mark ?? ''}" class:suspect={c.suspect} class:current={c.current} use:tip={`${c.short} ${c.subject}`}></span>
        {/each}
      </div>
      <ul class="commits">
        {#each search.commits as c (c.oid)}
          <li class:cleared={!c.suspect} class:current={c.current}>
            <span class="dot {c.mark ?? ''}" class:suspect={c.suspect}></span>
            <span class="mono">{c.short}</span>
            <span class="subject">{c.subject}</span>
            <span class="hint">
              {c.mark === "good" ? s.works : c.mark === "bad" ? s.broken : c.mark === "skip" ? s.skip : c.suspect ? s.legendSuspect : s.legendCleared}
            </span>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
</div>

<style>
  .result {
    border-color: color-mix(in srgb, var(--danger) 45%, var(--line)) !important;
  }

  .btn.good {
    border-color: var(--success);
    color: var(--success);
    background: var(--success-soft);
  }

  .strip {
    display: flex;
    gap: 2px;
    height: 18px;
  }

  .tick {
    flex: 1;
    min-width: 2px;
    border-radius: 2px;
    background: var(--line);
  }

  .tick.suspect,
  .dot.suspect {
    background: var(--accent);
  }

  .tick.good,
  .dot.good {
    background: var(--success);
  }

  .tick.bad,
  .dot.bad {
    background: var(--danger);
  }

  .tick.skip,
  .dot.skip {
    background: var(--warning);
  }

  .tick.current {
    outline: 2px solid var(--text);
    outline-offset: 1px;
  }

  .commits {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 12px;
  }

  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 4px 6px;
    border-radius: var(--radius-sm);
  }

  li.current {
    background: var(--accent-soft);
  }

  li.cleared .subject,
  li.cleared .mono {
    color: var(--text-faint);
  }

  .subject {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
    background: var(--line-strong);
  }
</style>
