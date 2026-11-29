<script lang="ts">
  import { slide } from "svelte/transition";
  import { api, type Branch, type Stash } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { safety } from "$lib/stores/safety.svelte";
  import { project } from "$lib/stores/project.svelte";
  import Icon from "../Icon.svelte";
  import { tip } from "$lib/tooltip";

  const t = $derived(i18n.t.advanced);

  let branches = $state<Branch[]>([]);
  let stashes = $state<Stash[]>([]);
  let creating = $state(false);
  let name = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);

  const local = $derived(branches.filter((b) => !b.remote));
  const remote = $derived(branches.filter((b) => b.remote));
  const palette = ["var(--accent-text)", "var(--danger)", "var(--success)", "var(--warning)"];

  const h = $derived(i18n.t.hub);
  const pending = $derived(project.status?.files.length ?? 0);

  async function stashNow() {
    const ok = await project.op(h.stashFailed, (p) => api.stashPush(p, undefined, true), h.stashed);
    if (ok) stashes = await api.repoStashes(project.repo!.path);
  }

  async function stashDo(s: Stash, action: "apply" | "pop" | "drop") {
    const ok = await project.op(h.stashFailed, (p) => api.stashAction(p, s.name, action), action === "drop" ? h.stashDropped : h.stashApplied);
    if (ok) stashes = await api.repoStashes(project.repo!.path);
  }

  $effect(() => {
    void project.status;
    const path = project.repo?.path;
    if (!path) return;
    api.repoBranches(path).then((b) => (branches = b), (e) => (error = String(e)));
    api.repoStashes(path).then((s) => (stashes = s), () => (stashes = []));
  });

  async function run(fn: () => Promise<void>) {
    busy = true;
    error = null;
    try {
      await fn();
      await project.refresh();
      branches = await api.repoBranches(project.repo!.path);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  const checkout = async (b: Branch) => {
    if (!b.current && (await safety.allow(project.repo!.path, { kind: "checkout", target: b.name }))) await run(() => api.branchCheckout(project.repo!.path, b.name));
  };

  function create() {
    const n = name.trim();
    if (!n) return;
    run(async () => {
      await api.branchCreate(project.repo!.path, n, true);
      name = "";
      creating = false;
    });
  }
</script>

<aside class="panel" aria-label={t.branches}>
  <div class="head">
    <span class="title">{t.local}</span>
    <button class="add" aria-label={t.newBranch} title={t.newBranch} onclick={() => (creating = !creating)}>
      <Icon name="plus" size={14} />
    </button>
  </div>

  {#if creating}
    <form class="new" transition:slide={{ duration: 160 }} onsubmit={(e) => (e.preventDefault(), create())}>
      <!-- svelte-ignore a11y_autofocus -->
      <input class="mono" placeholder={t.branchName} bind:value={name} autofocus aria-label={t.branchName} />
    </form>
  {/if}

  {#if error}<div class="error">{error}</div>{/if}

  {#each local as b, i (b.name)}
    <button class="br mono" class:current={b.current} disabled={busy} title={b.current ? b.name : t.switchHint} onclick={() => checkout(b)}>
      <span class="dot" style:background={b.current ? "var(--accent-text)" : palette[i % palette.length]}></span>
      <span class="name">{b.name}</span>
    </button>
  {/each}

  {#if remote.length}
    <div class="head"><span class="title">{t.remote}</span></div>
    {#each remote as b (b.name)}
      <button class="br mono muted" disabled={busy} title={t.switchHint} onclick={() => checkout(b)}>
        <span class="name">{b.name}</span>
      </button>
    {/each}
  {/if}

  <div class="head">
    <span class="title">{t.stash}</span>
    <button class="add" aria-label={h.stashNow} use:tip={h.stashNowHint} disabled={!pending} onclick={stashNow}>
      <Icon name="stash" size={14} />
    </button>
  </div>
  {#each stashes as s (s.name)}
    <div class="br muted stash" use:tip={s.name}>
      <span class="name">{s.message.replace(/^On [^:]+: /, "")}</span>
      <span class="stash-acts">
        <button aria-label={h.stashPop} use:tip={h.stashPopHint} onclick={() => stashDo(s, "pop")}><Icon name="upload" size={12} /></button>
        <button aria-label={h.stashApply} use:tip={h.stashApplyHint} onclick={() => stashDo(s, "apply")}><Icon name="copy" size={12} /></button>
        <button aria-label={h.stashDrop} use:tip={h.stashDropHint} onclick={() => stashDo(s, "drop")}><Icon name="trash" size={12} /></button>
      </span>
    </div>
  {:else}
    <div class="empty">{t.noStash}</div>
  {/each}
</aside>

<style>
  .stash {
    position: relative;
  }

  .stash-acts {
    display: none;
    gap: 2px;
    margin-left: auto;
  }

  .stash:hover .stash-acts {
    display: flex;
  }

  .stash-acts button {
    display: flex;
    padding: 3px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-muted);
  }

  .stash-acts button:hover {
    color: var(--text);
    background: var(--surface-2);
  }

  .add:disabled {
    opacity: 0.4;
  }

  .panel {
    width: 224px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 12px 8px;
    border-right: 1px solid var(--line);
    overflow: auto;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 10px 6px;
  }

  .head:first-child {
    padding-top: 2px;
  }

  .title {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .add {
    display: flex;
    padding: 3px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--accent-text);
  }

  .add:hover {
    background: var(--surface-2);
  }

  .new input {
    width: 100%;
    height: 30px;
    margin: 2px 0 6px;
    padding: 0 8px;
    font-size: 12px;
    border: 1px solid var(--accent);
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    color: var(--text);
    outline: 0;
  }

  .br {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 6px 10px;
    border: 0;
    border-radius: 7px;
    background: transparent;
    color: var(--text-2);
    font-size: 12.5px;
    text-align: left;
    transition: background-color var(--dur-fast);
  }

  button.br:hover {
    background: var(--surface-2);
  }

  .br.current {
    background: var(--selected);
    color: var(--text);
    font-weight: 600;
  }

  .br.muted {
    color: var(--text-muted);
  }

  .dot {
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 50%;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    padding: 4px 10px;
    font-size: 12px;
    color: var(--text-faint);
  }

  .error {
    margin: 4px 6px;
    padding: 6px 8px;
    font-size: 12px;
    border-radius: 6px;
    background: var(--danger-soft);
    color: var(--danger-text);
    user-select: text;
  }
</style>
