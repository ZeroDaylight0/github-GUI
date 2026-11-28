<script lang="ts">
  import { api, type Commit, type CommitFile, type Diff } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { layoutGraph } from "$lib/git/graph";
  import { project } from "$lib/stores/project.svelte";

  const t = $derived(i18n.t.advanced);
  const LANE = 16;
  const ROW = 34;
  const palette = ["var(--accent-text)", "var(--danger)", "var(--success)", "var(--warning)", "var(--accent)"];
  const colorOf = (i: number) => palette[i % palette.length];

  let commits = $state<Commit[]>([]);
  let selected = $state<Commit | null>(null);
  let files = $state<CommitFile[]>([]);
  let file = $state<string | null>(null);
  let diff = $state<Diff | null>(null);
  let error = $state<string | null>(null);

  const rows = $derived(layoutGraph(commits));
  const graphWidth = $derived(Math.min(8, Math.max(1, ...rows.map((r) => r.width))) * LANE + 8);

  // Reload history whenever the repository or its status changes (new commits, branch switch).
  $effect(() => {
    const path = project.repo?.path;
    void project.status;
    if (!path) return;
    api.repoLog(path).then(
      (list) => {
        commits = list;
        if (selected && !list.some((c) => c.oid === selected!.oid)) selected = null;
      },
      (e) => (error = String(e)),
    );
  });

  async function pick(c: Commit) {
    selected = c;
    file = null;
    diff = null;
    files = await api.commitFiles(project.repo!.path, c.oid);
    if (files[0]) openFile(files[0].path);
  }

  async function openFile(path: string, full = false) {
    file = path;
    diff = await api.commitDiff(project.repo!.path, selected!.oid, path, full);
  }

  const rtf = $derived(new Intl.RelativeTimeFormat(i18n.locale, { numeric: "auto" }));
  function ago(time: number) {
    const s = time - Date.now() / 1000;
    const abs = Math.abs(s);
    if (abs < 3600) return rtf.format(Math.round(s / 60), "minute");
    if (abs < 86400) return rtf.format(Math.round(s / 3600), "hour");
    if (abs < 86400 * 30) return rtf.format(Math.round(s / 86400), "day");
    return new Date(time * 1000).toLocaleDateString(i18n.locale);
  }

  function lineClass(line: string) {
    if (line.startsWith("+++") || line.startsWith("---") || line.startsWith("diff ") || line.startsWith("index ")) return "meta";
    if (line.startsWith("@@")) return "hunk";
    if (line.startsWith("+")) return "add";
    if (line.startsWith("-")) return "del";
    return "";
  }

  const diffLines = $derived(
    diff && !diff.binary
      ? diff.text.split("\n").filter((l) => !/^(diff |index |--- |\+\+\+ )/.test(l))
      : [],
  );

  function refClass(ref: string) {
    if (ref.startsWith("tag: ")) return "tag";
    if (ref.includes("/")) return ref.startsWith("origin/") ? "remote" : "local";
    return "local";
  }
</script>

<div class="history">
  <section class="list" aria-label={t.history}>
    {#if error}
      <div class="empty error">{error}</div>
    {:else if commits.length === 0}
      <div class="empty">{t.noCommits}</div>
    {:else}
      {#each rows as row (row.commit.oid)}
        <button class="commit" class:active={selected?.oid === row.commit.oid} onclick={() => pick(row.commit)}>
          <svg width={graphWidth} height={ROW} aria-hidden="true">
            {#each row.segments as s, i (i)}
              <path
                d="M {s.x1 * LANE + 10} {s.y1 * ROW} C {s.x1 * LANE + 10} {(s.y1 + s.y2) / 2 * ROW}, {s.x2 * LANE + 10} {(s.y1 + s.y2) / 2 * ROW}, {s.x2 * LANE + 10} {s.y2 * ROW}"
                stroke={colorOf(s.color)}
                stroke-width="2"
                fill="none"
              />
            {/each}
            <circle
              cx={row.column * LANE + 10}
              cy={ROW / 2}
              r={row.commit.parents.length > 1 ? 4 : 4.5}
              fill={row.commit.parents.length > 1 ? "var(--bg)" : colorOf(row.color)}
              stroke={colorOf(row.color)}
              stroke-width="2"
            />
          </svg>
          <span class="subject">
            {#each row.commit.refs.slice(0, 2) as ref (ref)}
              <span class="ref {refClass(ref)}">{ref.replace("tag: ", "")}</span>
            {/each}
            {#if row.commit.refs.length > 2}
              <span class="ref more" title={row.commit.refs.slice(2).join(", ")}>+{row.commit.refs.length - 2}</span>
            {/if}
            {row.commit.subject}
          </span>
          <span class="who">{row.commit.author}</span>
          <span class="mono when">{ago(row.commit.time)}</span>
          <span class="mono oid">{row.commit.oid.slice(0, 7)}</span>
        </button>
      {/each}
    {/if}
  </section>

  <section class="detail" aria-label={t.changes}>
    {#if !selected}
      <div class="empty">{t.pickCommit}</div>
    {:else}
      <header class="detail-head">
        <div class="detail-title">{selected.subject}</div>
        <div class="detail-meta">
          <span class="mono">{selected.oid.slice(0, 7)}</span>
          <span>{selected.author}</span>
          <span>{new Date(selected.time * 1000).toLocaleString(i18n.locale)}</span>
          <span>{fmt(t.filesChanged, { n: files.length })}</span>
        </div>
      </header>
      <div class="files">
        {#each files as f (f.path)}
          <button class="file mono" class:on={file === f.path} onclick={() => openFile(f.path)} title={f.path}>
            <span class="st st-{f.status}">{f.status}</span>
            <span class="fname">{f.path}</span>
            {#if f.additions !== null}
              <span class="plus">+{f.additions}</span><span class="minus">−{f.deletions}</span>
            {/if}
          </button>
        {/each}
      </div>
      <div class="diff mono">
        {#if diff?.binary}
          <div class="empty">{t.binary}</div>
        {:else if diff}
          {#each diffLines as line, i (i)}
            <div class="dl {lineClass(line)}">{line || " "}</div>
          {/each}
          {#if diff.truncated}
            <div class="truncated">
              {t.truncated}
              <button onclick={() => file && openFile(file, true)}>{t.showAnyway}</button>
            </div>
          {/if}
        {/if}
      </div>
    {/if}
  </section>
</div>

<style>
  .history {
    flex: 1;
    min-height: 0;
    display: flex;
    gap: 16px;
  }

  .list,
  .detail {
    min-width: 0;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    overflow: auto;
  }

  .list {
    flex: 1 1 50%;
    padding: 6px 0;
  }

  .detail {
    flex: 1 1 50%;
    display: flex;
    flex-direction: column;
  }

  .commit {
    width: 100%;
    height: 34px;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto auto auto;
    align-items: center;
    gap: 10px;
    padding: 0 12px 0 4px;
    border: 0;
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .commit:hover {
    background: var(--surface-2);
  }

  .commit.active {
    background: var(--selected);
    color: var(--text);
  }

  .subject {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ref {
    display: inline-block;
    margin-right: 6px;
    padding: 0 6px;
    font-family: var(--font-mono);
    font-size: 10.5px;
    line-height: 17px;
    border-radius: 5px;
    vertical-align: 1px;
  }

  .ref.local {
    background: var(--accent-soft);
    color: var(--accent-text);
  }

  .ref.remote {
    border: 1px solid var(--line-strong);
    color: var(--text-muted);
  }

  .ref.more {
    color: var(--text-faint);
    border: 1px dashed var(--line-strong);
  }

  .ref.tag {
    background: var(--success-soft);
    color: var(--success);
  }

  .who,
  .when,
  .oid {
    font-size: 11.5px;
    color: var(--text-faint);
    white-space: nowrap;
  }

  .detail-head {
    padding: 14px 16px 10px;
    border-bottom: 1px solid var(--line);
  }

  .detail-title {
    font-size: 14px;
    font-weight: 600;
    user-select: text;
  }

  .detail-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
    margin-top: 6px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .files {
    display: flex;
    flex-direction: column;
    padding: 6px;
    border-bottom: 1px solid var(--line);
    max-height: 180px;
    overflow: auto;
  }

  .file {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 5px 8px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-2);
    font-size: 12px;
    text-align: left;
  }

  .file:hover {
    background: var(--surface-2);
  }

  .file.on {
    background: var(--selected);
    color: var(--text);
  }

  .fname {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .st {
    width: 14px;
    font-weight: 600;
  }

  .st-A {
    color: var(--success);
  }

  .st-M,
  .st-R {
    color: var(--warning);
  }

  .st-D {
    color: var(--danger);
  }

  .plus {
    color: var(--success);
  }

  .minus {
    color: var(--danger);
  }

  .diff {
    flex: 1;
    overflow: auto;
    padding: 8px 0;
    font-size: 12px;
    line-height: 20px;
    background: var(--bg-sunken);
    user-select: text;
  }

  .dl {
    padding: 0 14px;
    white-space: pre;
    color: var(--text-2);
  }

  .dl.hunk {
    color: var(--text-faint);
    margin-top: 6px;
  }

  .dl.add {
    background: var(--diff-add-bg);
    color: var(--diff-add-text);
  }

  .dl.del {
    background: var(--diff-del-bg);
    color: var(--diff-del-text);
  }

  .truncated {
    margin: 10px 14px;
    padding: 10px 12px;
    border: 1px dashed var(--line-strong);
    border-radius: 8px;
    font-family: var(--font-sans);
    color: var(--text-muted);
  }

  .truncated button {
    margin-left: 8px;
    border: 0;
    background: transparent;
    color: var(--accent-text);
    text-decoration: underline;
  }

  .empty {
    display: grid;
    place-items: center;
    height: 100%;
    min-height: 160px;
    padding: 20px;
    color: var(--text-faint);
    font-family: var(--font-sans);
  }

  .error {
    color: var(--danger-text);
  }
</style>
