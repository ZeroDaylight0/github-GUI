<script lang="ts">
  import { api, type HostedRepo, type Issue, type PullRequest, type Release, type Tag, type WorkflowRun } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import { timeAgo } from "$lib/time";
  import { tip } from "$lib/tooltip";
  import Icon, { type IconName } from "./Icon.svelte";
  import NewPullDialog from "./NewPullDialog.svelte";
  import PullDialog from "./PullDialog.svelte";
  import RunLogDialog from "./RunLogDialog.svelte";

  let openPull = $state<number | null>(null);
  let openRun = $state<WorkflowRun | null>(null);

  let { kind }: { kind: "prs" | "issues" | "actions" | "releases" } = $props();
  const t = $derived(i18n.t.hub);

  let repo = $state<HostedRepo | null>(null);
  let filter = $state<"open" | "closed" | "all">("open");
  let pulls = $state<PullRequest[]>([]);
  let issues = $state<Issue[]>([]);
  let runs = $state<WorkflowRun[]>([]);
  let releases = $state<Release[]>([]);
  let tags = $state<Tag[]>([]);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let newPull = $state(false);
  let tagName = $state("");
  let tagMessage = $state("");

  const path = $derived(project.repo?.path ?? "");
  const branch = $derived(project.status?.branch.head ?? "");

  async function load() {
    if (!path) return;
    loading = true;
    error = null;
    try {
      repo = await api.hostingRepo(path);
      const f = repo.features;
      const missing = (kind === "issues" && !f.issues) || (kind === "actions" && !f.ci) || (kind === "releases" && !f.releases);
      if (missing) {
        error = fmt(t.notOnProvider, { name: titles[kind], provider: providerName[repo.provider] });
        if (kind === "releases") tags = await api.repoTags(path).catch(() => []);
        return;
      }
      if (kind === "prs") pulls = await api.hostingPulls(path, filter);
      else if (kind === "issues") issues = await api.hostingIssues(path, filter);
      else if (kind === "actions") runs = await api.hostingRuns(path);
      else {
        tags = await api.repoTags(path).catch(() => []);
        releases = await api.hostingReleases(path);
      }
    } catch (e) {
      error = String(e);
      if (kind === "releases") tags = await api.repoTags(path).catch(() => []);
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    void kind;
    void filter;
    void project.revision;
    void accounts.list.length;
    load();
  });

  const textColor = (hex: string) => {
    const n = parseInt(hex.slice(0, 6), 16);
    if (Number.isNaN(n)) return "inherit";
    const lum = (((n >> 16) & 255) * 299 + ((n >> 8) & 255) * 587 + (n & 255) * 114) / 1000;
    return lum > 150 ? "#1a1a1a" : "#fff";
  };

  function runIcon(r: WorkflowRun): { icon: IconName; cls: string; label: string } {
    if (r.status !== "completed") return { icon: "sync", cls: "running", label: t.runRunning };
    if (r.conclusion === "success") return { icon: "check", cls: "ok", label: t.runSuccess };
    if (r.conclusion === "cancelled" || r.conclusion === "skipped") return { icon: "close", cls: "muted", label: r.conclusion };
    return { icon: "warning", cls: "bad", label: t.runFailed };
  }

  async function createTag(e: Event) {
    e.preventDefault();
    const name = tagName.trim();
    if (!name) return;
    const ok = await project.op(t.tagFailed, (p) => api.tagCreate(p, name, "HEAD", tagMessage.trim() || undefined), fmt(t.tagCreated, { name }));
    if (ok) {
      tagName = "";
      tagMessage = "";
      tags = await api.repoTags(path);
    }
  }

  async function pushTag(name: string) {
    try {
      await api.tagPush(path, name);
      toasts.ok(fmt(t.tagPushed, { name }));
    } catch (e) {
      toasts.error(t.tagFailed, e);
    }
  }

  async function deleteTag(name: string) {
    const ok = await project.op(t.tagFailed, (p) => api.tagDelete(p, name), fmt(t.tagDeleted, { name }));
    if (ok) tags = await api.repoTags(path);
  }

  const providerName = { github: "GitHub", gitlab: "GitLab", gitea: "Gitea", bitbucket: "Bitbucket", azure: "Azure DevOps" } as const;
  const titles = $derived({ prs: i18n.t.advanced.prs, issues: i18n.t.advanced.issues, actions: i18n.t.advanced.actions, releases: i18n.t.advanced.releases });
</script>

{#if newPull && repo}
  <NewPullDialog head={branch} onclose={() => (newPull = false)} oncreated={() => ((newPull = false), load())} />
{/if}

{#if openRun}
  <RunLogDialog run={openRun} onclose={() => (openRun = null)} />
{/if}

{#if openPull !== null}
  <PullDialog number={openPull} onclose={() => (openPull = null)} onchange={load} />
{/if}

<div class="hosting">
  <header class="bar">
    <div class="where">
      <h2>{titles[kind]}</h2>
      {#if repo}
        <button class="repo-link mono" onclick={() => openExternal(repo!.webUrl)} use:tip={t.openOnHost}>
          {repo.owner}/{repo.name}<Icon name="external" size={12} />
        </button>
        {#if !repo.account}
          <button class="chip accent as-btn" onclick={() => accounts.openDialog()} use:tip={t.anonHint}>{t.anon}</button>
        {/if}
      {/if}
    </div>
    {#if kind === "prs" || kind === "issues"}
      <div class="filters" role="tablist">
        {#each [["open", t.open], ["closed", t.closed], ["all", t.all]] as [id, label] (id)}
          <button role="tab" aria-selected={filter === id} class:on={filter === id} onclick={() => (filter = id as typeof filter)}>{label}</button>
        {/each}
      </div>
    {/if}
    {#if kind === "prs"}
      <button class="btn primary small" onclick={() => (newPull = true)} disabled={!repo?.account} use:tip={repo?.account ? t.newPullHint : t.needAccount}>
        <Icon name="plus" size={13} />{t.newPull}
      </button>
    {/if}
    <button class="btn small icon" aria-label={t.reload} use:tip={t.reload} onclick={load} disabled={loading}>
      {#if loading}<span class="spinner"></span>{:else}<Icon name="sync" size={13} />{/if}
    </button>
  </header>

  {#if error}
    <div class="error-box">{error}</div>
    {#if !project.repo?.remotes.length}
      <p class="muted-text">{t.noRemoteHint}</p>
    {/if}
  {/if}

  <div class="list">
    {#if kind === "prs"}
      {#each pulls as p (p.number)}
        <button class="item" onclick={() => (openPull = p.number)}>
          <span class="state {p.state}" use:tip={p.draft ? t.draft : p.state}><Icon name="pr" size={15} /></span>
          <span class="main">
            <span class="title">{p.title} <span class="num mono">#{p.number}</span></span>
            <span class="meta">
              <span class="mono br">{p.head} → {p.base}</span> · {p.author} · {timeAgo(p.updatedAt)}
              {#if p.draft}<span class="chip">{t.draft}</span>{/if}
            </span>
          </span>
          <span class="labels">{#each p.labels as l (l.name)}<span class="label" style:background="#{l.color}" style:color={textColor(l.color)}>{l.name}</span>{/each}</span>
        </button>
      {:else}
        {#if !loading && !error}<div class="empty">{t.noPulls}</div>{/if}
      {/each}
    {:else if kind === "issues"}
      {#each issues as i (i.number)}
        <button class="item" onclick={() => openExternal(i.url)}>
          <span class="state {i.state}"><Icon name="issue" size={15} /></span>
          <span class="main">
            <span class="title">{i.title} <span class="num mono">#{i.number}</span></span>
            <span class="meta">{i.author} · {timeAgo(i.updatedAt)}</span>
          </span>
          <span class="labels">{#each i.labels as l (l.name)}<span class="label" style:background="#{l.color}" style:color={textColor(l.color)}>{l.name}</span>{/each}</span>
          {#if i.comments}<span class="comments"><Icon name="comment" size={13} />{i.comments}</span>{/if}
        </button>
      {:else}
        {#if !loading && !error}<div class="empty">{t.noIssues}</div>{/if}
      {/each}
    {:else if kind === "actions"}
      {#each runs as r (r.id)}
        {@const st = runIcon(r)}
        <button class="item" onclick={() => (openRun = r)} use:tip={t.runLogsHint}>
          <span class="run {st.cls}" use:tip={st.label}><Icon name={st.icon} size={14} stroke={2} /></span>
          <span class="main">
            <span class="title">{r.title}</span>
            <span class="meta"><b>{r.name}</b> · <span class="mono br">{r.branch}</span> · <span class="mono">{r.sha}</span> · {r.event} · {timeAgo(r.createdAt)}</span>
          </span>
        </button>
      {:else}
        {#if !loading && !error}<div class="empty">{t.noRuns}</div>{/if}
      {/each}
    {:else}
      <form class="tag-form" onsubmit={createTag}>
        <input class="input mono" placeholder="v1.0.0" bind:value={tagName} aria-label={t.tagName} />
        <input class="input" placeholder={t.tagMessage} bind:value={tagMessage} aria-label={t.tagMessage} />
        <button class="btn small" disabled={!tagName.trim()} use:tip={t.createTagHint}><Icon name="tag" size={13} />{t.createTag}</button>
      </form>
      {#if releases.length}<div class="group">{t.releasesOnHost}</div>{/if}
      {#each releases as r (r.tag)}
        <button class="item" onclick={() => openExternal(r.url)}>
          <span class="state open"><Icon name="box" size={15} /></span>
          <span class="main">
            <span class="title">{r.name} <span class="num mono">{r.tag}</span></span>
            <span class="meta">{timeAgo(r.publishedAt)} · {fmt(t.assetsN, { n: r.assets })} · {fmt(t.downloadsN, { n: r.downloads })}</span>
          </span>
          {#if r.prerelease}<span class="chip">{t.prerelease}</span>{/if}
          {#if r.draft}<span class="chip">{t.draft}</span>{/if}
        </button>
      {/each}
      <div class="group">{t.localTags}</div>
      {#each tags as tg (tg.name)}
        <div class="item static">
          <span class="state"><Icon name="tag" size={15} /></span>
          <span class="main">
            <span class="title mono">{tg.name}</span>
            <span class="meta"><span class="mono">{tg.oid}</span>{#if tg.message} · {tg.message}{/if} · {timeAgo(tg.time)}</span>
          </span>
          {#if project.repo?.remotes.length}
            <button class="btn small" onclick={() => pushTag(tg.name)} use:tip={t.pushTagHint}><Icon name="up" size={12} />{t.pushTag}</button>
          {/if}
          <button class="btn small icon" aria-label={t.deleteTag} use:tip={t.deleteTag} onclick={() => deleteTag(tg.name)}><Icon name="trash" size={12} /></button>
        </div>
      {:else}
        <div class="empty">{t.noTags}</div>
      {/each}
    {/if}
  </div>
</div>

<style>
  .hosting {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .bar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }

  .where {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
  }

  h2 {
    margin: 0;
    font-size: 16px;
  }

  .repo-link {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font-size: 12px;
  }

  .as-btn {
    cursor: pointer;
  }

  .filters {
    display: flex;
    gap: 2px;
    padding: 2px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .filters button {
    height: 26px;
    padding: 0 12px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
  }

  .filters button.on {
    background: var(--surface);
    color: var(--text);
  }

  .list {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .item {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 11px 14px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .item:hover:not(.static) {
    background: var(--surface-2);
  }

  .state {
    flex: none;
    display: flex;
    color: var(--text-faint);
  }

  .state.open {
    color: var(--success);
  }

  .state.merged {
    color: var(--accent-text);
  }

  .state.closed {
    color: var(--danger);
  }

  .run {
    width: 22px;
    height: 22px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--surface-2);
    color: var(--text-muted);
  }

  .run.ok {
    background: var(--success-soft);
    color: var(--success);
  }

  .run.bad {
    background: var(--danger-soft);
    color: var(--danger-text);
  }

  .run.running {
    background: var(--accent-soft);
    color: var(--accent-text);
    animation: g-spin 1.6s linear infinite;
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .title {
    color: var(--text);
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .num {
    font-weight: 400;
    color: var(--text-faint);
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .br {
    color: var(--text-muted);
  }

  .labels {
    display: flex;
    gap: 4px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .label {
    padding: 2px 8px;
    border-radius: 999px;
    font-size: 10.5px;
    font-weight: 600;
  }

  .comments {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-family: var(--font-mono);
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .empty {
    padding: 28px 14px;
    text-align: center;
    color: var(--text-faint);
  }

  .group {
    padding: 12px 14px 6px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .tag-form {
    display: flex;
    gap: 8px;
    padding: 12px 14px;
    border-bottom: 1px solid var(--line);
  }

  .tag-form .input {
    height: 30px;
  }

  .tag-form .input:first-child {
    width: 140px;
    flex: none;
  }

  .muted-text {
    margin: 0;
    color: var(--text-muted);
  }
</style>
