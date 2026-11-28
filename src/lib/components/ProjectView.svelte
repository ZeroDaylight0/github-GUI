<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { fade, fly } from "svelte/transition";
  import { api, type CommitPlan, type FileChange } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { looksSecret } from "$lib/git/checks";
  import { pickFolder } from "$lib/folders";
  import FileList from "./FileList.svelte";
  import CommitPanel from "./CommitPanel.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import HistoryView from "./HistoryView.svelte";
  import BranchesView from "./BranchesView.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";

  type View = "changes" | "history" | "branches";
  let view = $state<View>("changes");
  const tabs: { id: View; icon: IconName; label: () => string }[] = [
    { id: "changes", icon: "file", label: () => i18n.t.advanced.changes },
    { id: "history", icon: "history", label: () => i18n.t.advanced.history },
    { id: "branches", icon: "branch", label: () => i18n.t.advanced.branches },
  ];

  const t = $derived(i18n.t.project);

  const repo = $derived(project.repo!);
  const files = $derived(project.status?.files ?? []);

  // The whole project: pending changes plus every other file, shown as unchanged.
  const entries = $derived.by((): FileChange[] => {
    if (!settings.showUnchanged) return files;
    const changed = new Set(files.map((f) => f.path));
    const rest: FileChange[] = project.allFiles
      .filter((p) => !changed.has(p))
      .map((path) => ({ path, origPath: null, kind: "unchanged", staged: false, unstaged: false, size: null }));
    return [...files, ...rest];
  });
  const branch = $derived(project.status?.branch);
  const origin = $derived(repo.remotes.find((r) => r.name === "origin") ?? repo.remotes[0]);

  const selected = new SvelteSet<string>();
  let known = new Set<string>();
  let busy = $state(false);
  let notice = $state<{ kind: "ok" | "error"; text: string } | null>(null);
  let panel: ReturnType<typeof CommitPanel> | undefined = $state();

  // New files start ticked (except secrets); files that vanished drop out of the selection.
  $effect(() => {
    const paths = new Set(files.map((f) => f.path));
    for (const f of files) {
      if (!known.has(f.path) && !looksSecret(f.path)) selected.add(f.path);
    }
    for (const p of [...selected]) if (!paths.has(p)) selected.delete(p);
    known = paths;
  });

  async function commit(plans: CommitPlan[], push: boolean) {
    busy = true;
    notice = null;
    try {
      const done = await api.repoCommit(repo.path, plans);
      const label = done.length === 1 ? done[0].message : `${done.length} × commit`;
      notice = {
        kind: "ok",
        text: push ? `${label} — push: ${i18n.locale === "ru" ? "скоро" : "coming soon"}` : label,
      };
      panel?.reset();
      await project.refresh();
    } catch (e) {
      notice = { kind: "error", text: String(e) };
    } finally {
      busy = false;
    }
  }

  let described = $state(false);
  const guide = $derived([
    { title: i18n.t.guide.step1, hint: i18n.t.guide.step1Hint, done: selected.size > 0 },
    { title: i18n.t.guide.step2, hint: i18n.t.guide.step2Hint, done: described },
    { title: i18n.t.guide.step3, hint: i18n.t.guide.step3Hint, done: false },
  ]);
  const activeStep = $derived(guide.findIndex((s) => !s.done));

  const keyHint = (id: Parameters<typeof shortcuts.on>[0]) => (shortcuts.map[id] ? ` (${shortcuts.map[id]})` : "");

  $effect(() => {
    const showTab = (v: View) => () => {
      if (!repo.isRepo) return;
      if (v !== "changes" && settings.mode !== "advanced") settings.setMode("advanced");
      view = v;
    };
    const off = [
      shortcuts.on("refresh", () => project.refresh()),
      shortcuts.on("tabChanges", showTab("changes")),
      shortcuts.on("tabHistory", showTab("history")),
      shortcuts.on("tabBranches", showTab("branches")),
    ];
    return () => off.forEach((f) => f());
  });

  async function changeFolder() {
    const path = await pickFolder();
    if (path) await project.open(path);
  }

  function remoteLabel(url: string) {
    return url.replace(/^https?:\/\//, "").replace(/^git@([^:]+):/, "$1/").replace(/\.git$/, "");
  }
</script>

<div class="view">
  <nav class="side" aria-label={t.recent}>
    <div class="side-title">{t.recent}</div>
    {#each project.recent as p (p.path)}
      <button class="proj" class:active={p.path === repo.path} onclick={() => project.open(p.path)} title={p.path}>
        <span class="dot" class:changed={p.path === repo.path && files.length > 0}></span>
        <span class="proj-name">{p.name}</span>
        {#if p.path === repo.path && files.length > 0}
          <span class="mono badge">{files.length}</span>
        {/if}
      </button>
    {/each}
    <div class="grow"></div>
    <button class="proj" onclick={changeFolder}><Icon name="folder" />{t.openFolder}</button>
    <button class="proj" onclick={() => project.close()}><Icon name="download" />{t.cloneRepo}</button>
  </nav>

  <main class="main">
    <header class="head">
      <div class="who">
        <div class="name-row">
          <h1>{repo.name}</h1>
          {#if branch?.head}
            <span class="pill mono"><Icon name="branch" size={12} />{branch.head}</span>
          {/if}
          {#if branch?.unborn}
            <span class="pill muted">{t.unborn}</span>
          {/if}
        </div>
        <div class="paths">
          <span class="mono">{repo.path}</span>
          {#if origin}
            <span class="link">{remoteLabel(origin.url)}</span>
          {:else if repo.isRepo}
            <span>{t.noRemote}</span>
          {/if}
        </div>
      </div>
      <button class="ghost" onclick={() => project.refresh()} disabled={!repo.isRepo} title={t.refresh + keyHint("refresh")}>
        <Icon name="sync" />{t.refresh}
      </button>
      <button class="ghost" onclick={changeFolder} title={t.changeFolder + keyHint("openFolder")}>
        <Icon name="folder" />{t.changeFolder}
      </button>
    </header>

    {#if notice}
      <div class="notice {notice.kind}" transition:fly={{ y: -6, duration: 200 }}>
        <Icon name={notice.kind === "ok" ? "check" : "warning"} />
        <span>{notice.text}</span>
        <button class="x" aria-label="×" onclick={() => (notice = null)}><Icon name="close" size={13} /></button>
      </div>
    {/if}

    {#if !repo.isRepo}
      <section class="init" in:fade={{ duration: 200 }}>
        <div class="init-icon"><Icon name="branch" size={24} stroke={1.5} /></div>
        {#if repo.parentRepo}
          <h2>{t.parentTitle}</h2>
          <p>{fmt(t.parentHint, { path: repo.parentRepo })}</p>
          <div class="row">
            <button class="primary" onclick={() => project.open(repo.parentRepo!)}>{t.openParent}</button>
            <button class="ghost" onclick={() => project.initRepo()}>{t.initHere}</button>
          </div>
        {:else}
          <h2>{t.notRepoTitle}</h2>
          <p>{t.notRepoHint}</p>
          <button class="primary" onclick={() => project.initRepo()} disabled={project.loading}>{t.initGit}</button>
        {/if}
      </section>
    {:else}
      {#if settings.mode === "advanced"}
        <div class="tabs" role="tablist" aria-label={i18n.t.advanced.sections}>
          {#each tabs as tab (tab.id)}
            <button role="tab" aria-selected={view === tab.id} class:on={view === tab.id} onclick={() => (view = tab.id)}>
              <Icon name={tab.icon} size={15} />{tab.label()}
              {#if tab.id === "changes" && files.length}<span class="mono count">{files.length}</span>{/if}
            </button>
          {/each}
        </div>
      {/if}
      {#if settings.mode === "advanced" && view === "history"}
        <HistoryView />
      {:else if settings.mode === "advanced" && view === "branches"}
        <BranchesView />
      {:else}
        {#if settings.showHints && settings.mode === "simple"}
          <ol class="guide" aria-label={i18n.t.guide.step1}>
            {#if files.length === 0}
              <li class="guide-empty"><Icon name="info" size={15} />{i18n.t.guide.noChanges}</li>
            {:else}
              {#each guide as step, i (i)}
                <li class="step" class:done={step.done} class:current={i === activeStep}>
                  <span class="num">{#if step.done}<Icon name="check" size={13} stroke={2.4} />{:else}{i + 1}{/if}</span>
                  <span class="step-text">
                    <span class="step-title">{step.title}</span>
                    <span class="step-hint">{step.hint}</span>
                  </span>
                </li>
                {#if i < guide.length - 1}<li class="sep" aria-hidden="true"></li>{/if}
              {/each}
            {/if}
            <li class="guide-x">
              <button aria-label={i18n.t.guide.hide} title={i18n.t.guide.hide} onclick={() => settings.update("showHints", false)}>
                <Icon name="close" size={13} />
              </button>
            </li>
          </ol>
        {/if}
        <div class="work">
          <FileList files={entries} {selected} />
          <CommitPanel bind:this={panel} bind:described {files} {selected} {busy} oncommit={commit} />
        </div>
      {/if}
    {/if}
  </main>
</div>

<style>
  .view {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
    overflow: hidden;
  }

  .side {
    width: 236px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 14px 10px;
    background: var(--bg-sunken);
    border-right: 1px solid var(--line);
    overflow: auto;
  }

  .side-title {
    padding: 4px 10px 8px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .proj {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
    transition: background-color var(--dur-fast);
  }

  .proj:hover {
    background: var(--surface-2);
  }

  .proj.active {
    background: var(--selected);
    color: var(--text);
  }

  .proj-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    width: 8px;
    height: 8px;
    flex: none;
    border-radius: 50%;
    background: var(--success);
  }

  .dot.changed {
    background: var(--danger);
  }

  .badge {
    padding: 1px 7px;
    font-size: 11px;
    border-radius: var(--radius-pill);
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .grow {
    flex: 1;
  }

  .main {
    flex: 1;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 20px 22px;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
  }

  .who {
    flex: 1 1 320px;
    min-width: 0;
  }

  .name-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  h1 {
    margin: 0;
    font-size: 22px;
    font-weight: 700;
    letter-spacing: -0.01em;
  }

  .pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 3px 9px;
    font-size: 11.5px;
    border-radius: var(--radius-pill);
    color: var(--text-2);
    background: var(--surface-2);
    border: 1px solid var(--line-strong);
  }

  .pill.muted {
    color: var(--text-faint);
  }

  .paths {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    margin-top: 6px;
    font-size: 12.5px;
    color: var(--text-muted);
  }

  .link {
    color: var(--accent-text);
  }

  .ghost {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 14px;
    border: 1px solid var(--line-strong);
    border-radius: 8px;
    background: var(--surface);
    color: var(--text-2);
    transition: border-color var(--dur-fast);
  }

  .ghost:hover:not(:disabled) {
    border-color: var(--line-focus);
  }

  .ghost:disabled {
    opacity: 0.5;
  }

  .notice {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 14px;
    border-radius: var(--radius-md);
    border: 1px solid var(--line-strong);
    background: var(--surface);
  }

  .notice.ok :global(svg) {
    color: var(--success);
  }

  .notice.error {
    border-color: var(--danger);
    background: var(--danger-soft);
    color: var(--danger-text);
  }

  .notice span {
    flex: 1;
    user-select: text;
  }

  .x {
    display: flex;
    border: 0;
    background: transparent;
    color: var(--text-faint);
  }

  .init {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    text-align: center;
    padding: 40px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .init-icon {
    width: 52px;
    height: 52px;
    display: grid;
    place-items: center;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .init h2 {
    margin: 6px 0 0;
    font-size: 18px;
  }

  .init p {
    max-width: 460px;
    margin: 0 0 8px;
    color: var(--text-muted);
  }

  .row {
    display: flex;
    gap: 10px;
  }

  .primary {
    padding: 11px 18px;
    border: 0;
    border-radius: var(--radius-md);
    background: var(--accent);
    color: var(--on-accent);
    font-size: 14px;
    font-weight: 600;
  }

  .primary:hover {
    background: var(--accent-hover);
  }

  .guide {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    padding: 10px 12px;
    list-style: none;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .step {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
    flex: 1;
    opacity: 0.55;
    transition: opacity var(--dur-med);
  }

  .step.current,
  .step.done {
    opacity: 1;
  }

  .num {
    width: 24px;
    height: 24px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    font-size: 12px;
    font-weight: 700;
    background: var(--surface-2);
    border: 1px solid var(--line-strong);
    color: var(--text-muted);
    transition:
      background-color var(--dur-med),
      color var(--dur-med);
  }

  .step.current .num {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }

  .step.done .num {
    background: var(--success-soft);
    border-color: transparent;
    color: var(--success);
  }

  .step-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .step-title {
    font-weight: 600;
  }

  .step-hint {
    font-size: 0.9em;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sep {
    width: 24px;
    height: 1px;
    flex: none;
    background: var(--line-strong);
  }

  .guide-empty {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--text-muted);
  }

  .guide-x button {
    display: flex;
    padding: 4px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-faint);
  }

  .guide-x button:hover {
    color: var(--text);
    background: var(--surface-2);
  }

  .tabs {
    display: flex;
    gap: 4px;
    margin-bottom: -4px;
  }

  .tabs button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 7px 14px;
    border: 1px solid transparent;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    transition:
      background-color var(--dur-fast),
      color var(--dur-fast);
  }

  .tabs button:hover {
    color: var(--text);
  }

  .tabs button.on {
    background: var(--surface);
    border-color: var(--line);
    color: var(--text);
    font-weight: 600;
  }

  .count {
    padding: 0 6px;
    font-size: 11px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .work {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 16px;
  }

  /* Narrow windows stack the panels; the column then scrolls instead of the whole app. */
  @media (max-width: 1020px) {
    .work {
      flex-direction: column;
      overflow: auto;
    }
  }
</style>
