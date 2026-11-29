<script lang="ts">
  import { api, type Branch, type Diff, type Workspace } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { parseDiff, hunkPatch } from "$lib/git/patch";
  import { tip } from "$lib/tooltip";
  import ConfirmDialog from "../ConfirmDialog.svelte";
  import Icon from "../Icon.svelte";
  import DiffBlock from "./DiffBlock.svelte";
  import "./stage.css";

  const s = $derived(i18n.t.stage);
  const path = $derived(project.repo!.path);

  let list = $state.raw<Workspace[] | null>(null);
  let branches = $state.raw<Branch[]>([]);
  let name = $state("");
  let base = $state("HEAD");
  let busy = $state(false);
  let removing = $state<Workspace | null>(null);

  let agent = $state(remembered("grafit.workspaces.agent"));
  let testCmd = $state(remembered("grafit.workspaces.test"));
  let picked = $state<Record<string, string[]>>({});
  let open = $state<{ branch: string; file: string; diff: Diff } | null>(null);
  let tests = $state<Record<string, { running: string } | { code: number; output: string }>>({});

  function remembered(key: string) {
    try {
      return localStorage.getItem(key) ?? "";
    } catch {
      return "";
    }
  }

  function remember(key: string, value: string) {
    try {
      localStorage.setItem(key, value);
    } catch {
      /* remembering commands is a convenience */
    }
  }

  async function load() {
    try {
      [list, branches] = await Promise.all([api.workspaceList(path), api.repoBranches(path)]);
    } catch (e) {
      list = [];
      toasts.error(i18n.t.hub.opFailed, e);
    }
  }

  $effect(() => {
    void project.revision;
    load();
  });

  async function act(fn: () => Promise<unknown>, done?: string) {
    busy = true;
    try {
      await fn();
      if (done) toasts.ok(done);
      await project.refresh();
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    } finally {
      busy = false;
      await load();
    }
  }

  const create = () =>
    act(async () => {
      await api.workspaceCreate(path, name, base);
      name = "";
    }, s.created);

  async function show(w: Workspace, file: string) {
    if (open?.branch === w.branch && open.file === file) {
      open = null;
      return;
    }
    try {
      open = { branch: w.branch, file, diff: await api.workspaceDiff(path, w.branch, file) };
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    }
  }

  function pick(branch: string, file: string, on: boolean) {
    const now = picked[branch] ?? [];
    picked[branch] = on ? [...now, file] : now.filter((f) => f !== file);
  }

  const take = (w: Workspace) =>
    act(async () => {
      await api.workspaceTake(path, w.branch, picked[w.branch] ?? []);
      picked[w.branch] = [];
    }, s.taken);

  const takeHunk = (index: number) =>
    act(() => api.patchApply(path, hunkPatch(parseDiff(open!.diff.text), index), false, false), s.taken);

  const takeCommit = (oid: string) => act(() => api.commitCherryPick(path, oid), s.taken);

  function launch(w: Workspace) {
    remember("grafit.workspaces.agent", agent);
    act(() => api.workspaceStart(path, w.branch, agent));
  }

  async function test(w: Workspace) {
    remember("grafit.workspaces.test", testCmd);
    const id = crypto.randomUUID();
    tests[w.branch] = { running: id };
    try {
      tests[w.branch] = await api.workspaceTest(path, w.branch, testCmd, id);
    } catch (e) {
      delete tests[w.branch];
      toasts.error(i18n.t.hub.opFailed, e);
    }
    await load();
  }

  const hunks = $derived(open && !open.diff.truncated ? parseDiff(open.diff.text).hunks : []);
</script>

{#if removing}
  {@const w = removing}
  <ConfirmDialog
    title={fmt(s.discardTitle, { name: w.name })}
    text={s.discardText}
    confirm={s.discardWorkspace}
    danger
    onconfirm={() => act(() => api.workspaceRemove(path, w.branch, true))}
    onclose={() => (removing = null)}
  />
{/if}

<div class="stage">
  <section class="card">
    <div class="row">
      <h2 class="grow"><Icon name="layers" size={15} />{s.workspaces}</h2>
      <button class="btn small icon" aria-label={s.refresh} use:tip={s.refresh} disabled={busy} onclick={load}><Icon name="sync" size={12} /></button>
    </div>
    <p class="hint">{s.workspacesIntro}</p>
    <form class="row" onsubmit={(e) => (e.preventDefault(), create())}>
      <label class="label grow">{s.taskName}<input class="input" bind:value={name} /></label>
      <label class="label">
        {s.startFrom}
        <select class="input" bind:value={base}>
          <option value="HEAD">HEAD</option>
          {#each branches as b (b.name)}<option value={b.name}>{b.name}</option>{/each}
        </select>
      </label>
      <button class="btn primary" disabled={busy || !name.trim()}><Icon name="plus" size={12} />{s.create}</button>
    </form>
    <div class="row">
      <label class="label grow">{s.agentCommand}<input class="input mono" placeholder={s.agentPlaceholder} bind:value={agent} /></label>
      <label class="label grow">{s.testCommand}<input class="input mono" placeholder="npm test" bind:value={testCmd} /></label>
    </div>
  </section>

  {#if list && list.length === 0}
    <section class="card"><p class="hint">{s.noWorkspaces}</p></section>
  {/if}

  {#each list ?? [] as w (w.branch)}
    {@const result = tests[w.branch]}
    {@const chosen = picked[w.branch] ?? []}
    <section class="card" aria-label={w.name}>
      <div class="row">
        <div class="grow">
          <strong>{w.name}</strong>
          <p class="hint mono">{w.branch} · {w.present ? w.path : s.missingFolder}</p>
        </div>
        <button class="btn small primary" disabled={busy || !w.present || !agent.trim()} onclick={() => launch(w)}><Icon name="terminal" size={12} />{s.launch}</button>
        {#if result && "running" in result}
          <button class="btn small" onclick={() => api.commandCancel(result.running)}><span class="spinner"></span>{s.stop}</button>
        {:else}
          <button class="btn small" disabled={busy || !w.present || !testCmd.trim()} onclick={() => test(w)}><Icon name="play" size={12} />{s.runTests}</button>
        {/if}
        <button class="btn small danger" disabled={busy} onclick={() => (removing = w)}><Icon name="trash" size={12} />{s.discardWorkspace}</button>
      </div>
      <div class="row">
        <span class="chip">{fmt(s.changedFiles, { n: w.files.length })}</span>
        <span class="chip">{fmt(s.taskCommits, { n: w.commits.length })}</span>
        {#if w.uncommitted}<span class="chip accent">{fmt(s.notCommitted, { n: w.uncommitted })}</span>{/if}
        {#if result && "code" in result}
          <span class="chip" class:ok={result.code === 0} class:bad={result.code !== 0}>
            {result.code === 0 ? s.testsPassed : fmt(s.testsFailed, { code: result.code })}
          </span>
        {/if}
      </div>
      {#if result && "code" in result && result.output}<pre>{result.output}</pre>{/if}

      {#each w.commits as c (c.oid)}
        <div class="row commit">
          <span class="mono hint">{c.oid}</span>
          <span class="grow">{c.subject}</span>
          <button class="btn small" disabled={busy} onclick={() => takeCommit(c.oid)}>{s.pickCommit}</button>
        </div>
      {/each}

      {#if w.files.length}
        <ul class="files">
          {#each w.files as f (f.path)}
            <li>
              <input type="checkbox" aria-label={f.path} checked={chosen.includes(f.path)} onchange={(e) => pick(w.branch, f.path, e.currentTarget.checked)} />
              <span class="st mono st-{f.status}">{f.status}</span>
              <button class="name mono" aria-expanded={open?.branch === w.branch && open.file === f.path} onclick={() => show(w, f.path)}>{f.path}</button>
            </li>
            {#if open?.branch === w.branch && open.file === f.path}
              <li class="diff mono">
                {#if hunks.length > 1}
                  <div class="row hunks">
                    {#each hunks as h, i (i)}
                      <button class="btn small" disabled={busy} onclick={() => takeHunk(i)} use:tip={h.header}><Icon name="plus" size={11} />{s.takeHunk} {i + 1}</button>
                    {/each}
                  </div>
                {/if}
                <DiffBlock text={open.diff.text} path={f.path} />
              </li>
            {/if}
          {/each}
        </ul>
        <div class="row">
          <button class="btn small primary" disabled={busy || chosen.length === 0} onclick={() => take(w)}><Icon name="download" size={12} />{fmt(s.take, { n: chosen.length })}</button>
        </div>
      {/if}
    </section>
  {/each}
</div>

<style>
  .commit {
    font-size: 12.5px;
  }

  .files {
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: 12px;
  }

  .files li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 0;
  }

  .files li.diff {
    display: block;
    max-height: 320px;
    overflow: auto;
    margin: 4px 0 6px;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    user-select: text;
  }

  .hunks {
    padding: 6px 8px;
    font-family: var(--font-sans);
  }

  .st {
    width: 12px;
    flex: none;
    color: var(--warning);
  }

  .st-A {
    color: var(--success);
  }

  .st-D {
    color: var(--danger);
  }

  .name {
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--text-2);
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name:hover {
    color: var(--accent-text);
  }
</style>
