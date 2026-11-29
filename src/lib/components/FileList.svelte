<script lang="ts">
  import { tip } from "$lib/tooltip";
  import { draggable } from "$lib/dnd.svelte";
  import { draft } from "$lib/stores/commitDraft.svelte";

  /** Dragging a ticked file takes all ticked files along. */
  function dragData(path: string) {
    if (draft.mode !== "split") return null;
    const many = selected.has(path) ? [...selected].filter((p) => !assigned.has(p)) : [path];
    return { payload: many.length ? many : [path], label: path.split("/").pop() ?? path };
  }
  import type { SvelteSet } from "svelte/reactivity";
  import type { ChangeKind, FileChange } from "$lib/api";
  import { i18n, fmt, formatSize, plural } from "$lib/i18n/index.svelte";
  import { buildTree, flatten, type Row, type TreeFolder } from "$lib/git/tree";
  import { looksSecret, needsLfs } from "$lib/git/checks";
  import Icon from "./Icon.svelte";
  import VirtualRows from "./VirtualRows.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";

  type Filter = "pending" | "changed" | "added" | "deleted" | "conflicts" | "all";
  type Sort = "path" | "name" | "status" | "size";

  let {
    files,
    selected,
    assigned = new Map(),
    onunassign,
    onopen,
    ondiscard,
  }: {
    /** Show the diff of a pending change. */
    onopen?: (change: FileChange) => void;
    /** Throw away a pending change. */
    ondiscard?: (change: FileChange) => void;
    files: FileChange[];
    selected: SvelteSet<string>;
    /** Files already placed in a queued commit, with the commit number. */
    assigned?: Map<string, number>;
    onunassign?: (path: string) => void;
  } = $props();

  const t = $derived(i18n.t.files);

  let query = $state("");
  let searchInput: HTMLInputElement | undefined = $state();
  $effect(() => shortcuts.on("focusSearch", () => searchInput?.focus()));
  let filter = $state<Filter>("all");
  let sort = $state<Sort>("path");
  // Folders with changes start open, untouched folders start closed; the user's clicks override both.
  let opened = $state(new Set<string>());
  let closed = $state(new Set<string>());

  // One collator instead of localeCompare: sorting 300 000 names drops from tens of seconds to well under one.
  const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });
  const isNew = (k: ChangeKind) => k === "added" || k === "untracked";
  const isChange = (f: FileChange) => f.kind !== "unchanged";
  /** A file can be ticked when it has changes and is not already in a queued commit. */
  const pickable = (f: FileChange) => isChange(f) && !assigned.has(f.path);
  const changes = $derived(files.filter(isChange));
  const pickableCount = $derived(changes.filter((f) => !assigned.has(f.path)).length);

  const counts = $derived({
    all: files.length,
    pending: changes.length,
    changed: files.filter((f) => f.kind === "modified" || f.kind === "renamed" || f.kind === "typechanged").length,
    added: files.filter((f) => isNew(f.kind)).length,
    deleted: files.filter((f) => f.kind === "deleted").length,
    conflicts: files.filter((f) => f.kind === "conflicted").length,
  });

  const visible = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return files.filter((f) => {
      if (q && !f.path.toLowerCase().includes(q)) return false;
      switch (filter) {
        case "pending":
          return isChange(f);
        case "changed":
          return f.kind === "modified" || f.kind === "renamed" || f.kind === "typechanged";
        case "added":
          return isNew(f.kind);
        case "deleted":
          return f.kind === "deleted";
        case "conflicts":
          return f.kind === "conflicted";
        default:
          return true;
      }
    });
  });

  const kindOrder: Record<ChangeKind, number> = {
    conflicted: 0,
    modified: 1,
    renamed: 2,
    typechanged: 3,
    added: 4,
    untracked: 5,
    copied: 6,
    deleted: 7,
    unchanged: 8,
  };

  function collapsedSet(root: TreeFolder): Set<string> {
    const out = new Set<string>();
    const walk = (folder: TreeFolder) => {
      for (const c of folder.children) {
        if (c.type !== "folder") continue;
        const hasChanges = c.changes.length > 0;
        if (closed.has(c.path) || (!opened.has(c.path) && !hasChanges)) out.add(c.path);
        walk(c);
      }
    };
    walk(root);
    return out;
  }

  const asTree = $derived(sort === "path" && !query.trim());
  const tree = $derived(asTree ? buildTree(visible) : null);
  const collapsed = $derived(tree ? collapsedSet(tree) : new Set<string>());

  // A tree reads best for browsing; any other sort or a search switches to a flat list.

  const rows: Row[] = $derived.by(() => {
    if (tree) return flatten(tree, collapsed);
    const list = [...visible];
    const name = (p: string) => p.slice(p.lastIndexOf("/") + 1);
    if (sort === "name") list.sort((a, b) => collator.compare(name(a.path), name(b.path)));
    else if (sort === "status") list.sort((a, b) => kindOrder[a.kind] - kindOrder[b.kind]);
    else if (sort === "size") list.sort((a, b) => (b.size ?? 0) - (a.size ?? 0));
    else list.sort((a, b) => collator.compare(a.path, b.path));
    return list.map((change) => ({ node: { type: "file", name: change.path, path: change.path, change }, depth: 0 }));
  });

  const visibleChanges = $derived(visible.filter(pickable));
  const selectedVisible = $derived(visibleChanges.filter((f) => selected.has(f.path)).length);
  const allChecked = $derived(visibleChanges.length > 0 && selectedVisible === visibleChanges.length);
  const someChecked = $derived(selectedVisible > 0 && !allChecked);

  function toggleAll() {
    if (allChecked) visibleChanges.forEach((f) => selected.delete(f.path));
    else visibleChanges.forEach((f) => !looksSecret(f.path) && selected.add(f.path));
  }

  function toggleFolder(folderFiles: FileChange[]) {
    const pending = folderFiles.filter(pickable);
    const all = pending.every((f) => selected.has(f.path));
    pending.forEach((f) => (all ? selected.delete(f.path) : selected.add(f.path)));
  }

  function toggleCollapse(path: string) {
    const isClosed = collapsed.has(path);
    const o = new Set(opened);
    const c = new Set(closed);
    if (isClosed) {
      o.add(path);
      c.delete(path);
    } else {
      c.add(path);
      o.delete(path);
    }
    opened = o;
    closed = c;
  }

  function toggleFile(path: string) {
    if (selected.has(path)) selected.delete(path);
    else selected.add(path);
  }

  const statusLetter: Record<ChangeKind, string> = {
    added: "A",
    untracked: "A",
    modified: "M",
    deleted: "D",
    renamed: "R",
    copied: "C",
    conflicted: "!",
    typechanged: "T",
    unchanged: "",
  };

  const filters: { id: Filter; label: () => string }[] = [
    { id: "all", label: () => t.all },
    { id: "pending", label: () => t.pending },
    { id: "changed", label: () => t.changed },
    { id: "added", label: () => t.added },
    { id: "deleted", label: () => t.deleted },
    { id: "conflicts", label: () => t.conflicts },
  ];
</script>

<section class="panel" aria-label={t.title}>
  <div class="toolbar">
    <label class="search">
      <Icon name="search" />
      <span class="sr-only">{t.search}</span>
      <input bind:this={searchInput} placeholder={t.search} bind:value={query} />
    </label>
    {#each filters as f (f.id)}
      {#if f.id === "all" || counts[f.id] > 0}
        <button class="chip" class:active={filter === f.id} onclick={() => (filter = f.id)}>
          {f.label()} <span class="mono count">{counts[f.id]}</span>
        </button>
      {/if}
    {/each}
    <label class="sort">
      <span class="sr-only">{t.sortBy}</span>
      <select bind:value={sort}>
        <option value="path">{t.sortPath}</option>
        <option value="name">{t.sortName}</option>
        <option value="status">{t.sortStatus}</option>
        <option value="size">{t.sortSize}</option>
      </select>
    </label>
  </div>

  {#if files.length === 0}
    <div class="empty">
      <span class="empty-icon"><Icon name="folder" size={20} /></span>
      {t.emptyFolder}
    </div>
  {:else}
    <div class="summary">
      {#if changes.length > 0}
        <input
          type="checkbox"
          checked={allChecked}
          indeterminate={someChecked}
          onchange={toggleAll}
          aria-label={t.selectAll}
        />
        <span>{fmt(t.selected, { n: selected.size, total: pickableCount })}</span>
        {#if assigned.size}<span class="queued">{fmt(t.queued, { n: assigned.size })}</span>{/if}
        <span class="grow"></span>
        <span>{t.pickHint}</span>
      {:else}
        <span class="clean"><Icon name="check" size={14} />{t.clean}</span>
        <span class="grow"></span>
        <span>{plural(t.files, files.length, i18n.locale)}</span>
      {/if}
    </div>

    <div class="rows">
      <VirtualRows items={rows} key={(row) => row.node.path + row.node.type} label={t.title}>
        {#snippet empty()}<div class="empty small">{t.nothingFound}</div>{/snippet}
        {#snippet row(row)}
        {#if row.node.type === "folder"}
          {@const folder = row.node}
          {@const pending = folder.changes.filter(pickable).length}
          {@const n = folder.changes.filter((f) => selected.has(f.path)).length}
          <div class="row" class:dim={pending === 0} style:padding-left="{12 + row.depth * 22}px">
            {#if pending === 0}
              <span class="no-check"></span>
            {:else}
              <input
                type="checkbox"
                checked={n === pending}
                indeterminate={n > 0 && n < pending}
                onchange={() => toggleFolder(folder.changes)}
                aria-label={folder.name}
              />
            {/if}
            <button class="folder" onclick={() => toggleCollapse(folder.path)} aria-expanded={!collapsed.has(folder.path)}>
              <span class="chev" class:closed={collapsed.has(folder.path)}><Icon name="chevronDown" size={13} /></span>
              <span class="folder-icon"><Icon name="folder" /></span>
              <span class="name strong">{folder.name}</span>
            </button>
            <span class="mono meta">
              {#if pending > 0}<span class="pending">{pending}</span>&nbsp;/&nbsp;{/if}{plural(t.files, folder.count, i18n.locale)}
            </span>
            <span></span>
          </div>
        {:else}
          {@const change = row.node.change}
          {@const secret = looksSecret(change.path)}
          {@const big = needsLfs(change.size)}
          {@const unchanged = change.kind === "unchanged"}
          <div
            class="row"
            class:danger={secret && !unchanged}
            class:dim={unchanged}
            class:grab={!unchanged && draft.mode === "split"}
            style:padding-left="{12 + row.depth * 22}px"
            use:draggable={() => (unchanged ? null : dragData(change.path))}
          >
            {#if unchanged}
              <span class="no-check"></span>
            {:else if assigned.has(change.path)}
              <button
                class="slot mono"
                title={i18n.t.commit.returnFile}
                aria-label={`${change.path}: ${fmt(i18n.t.commit.inCommit, { n: assigned.get(change.path) ?? 0 })}`}
                onclick={() => onunassign?.(change.path)}
              >
                {assigned.get(change.path)}
              </button>
            {:else}
              <input
                type="checkbox"
                checked={selected.has(change.path)}
                onchange={() => toggleFile(change.path)}
                aria-label={change.path}
              />
            {/if}
            <span class="file">
              <span class="file-icon" class:warn={secret}><Icon name={secret ? "warning" : "file"} /></span>
              {#if unchanged || !onopen}
                <span class="name" class:struck={change.kind === "deleted"} title={change.path}>{row.node.name}</span>
              {:else}
                <button class="name as-link" class:struck={change.kind === "deleted"} use:tip={i18n.t.hub.showDiff} onclick={() => onopen(change)}>{row.node.name}</button>
              {/if}
              {#if change.origPath}
                <span class="mono meta">← {change.origPath}</span>
              {/if}
              {#if secret && !unchanged}
                <span class="note danger-note">{t.secret}</span>
              {:else if big && change.size !== null}
                <span class="badge">{fmt(t.big, { size: formatSize(change.size, i18n.locale) })}</span>
              {/if}
            </span>
            <span class="mono meta with-act">
              {#if !unchanged && ondiscard}
                <button class="row-act" aria-label={i18n.t.hub.discard} use:tip={i18n.t.hub.discardHint} onclick={() => ondiscard(change)}>
                  <Icon name="undo" size={13} />
                </button>
              {/if}
              {#if change.size !== null && !secret}{formatSize(change.size, i18n.locale)}{/if}
            </span>
            <span class="mono st st-{change.kind}">{statusLetter[change.kind]}</span>
          </div>
        {/if}
        {/snippet}
      </VirtualRows>
    </div>
  {/if}
</section>

<style>
  .row.grab {
    cursor: grab;
  }

  .as-link {
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
    font: inherit;
    cursor: pointer;
  }

  .as-link:hover {
    color: var(--accent-text);
    text-decoration: underline;
  }

  .with-act {
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
    gap: 8px;
  }

  .row-act {
    display: flex;
    padding: 3px;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: var(--text-faint);
    opacity: 0;
    transition: opacity var(--dur-fast);
  }

  .row:hover .row-act {
    opacity: 1;
  }

  .row-act:hover {
    color: var(--danger);
    background: var(--surface-2);
  }

  .panel {
    flex: 3 1 460px;
    min-width: 0;
    min-height: 0;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 12px;
    border-bottom: 1px solid var(--line);
  }

  .search {
    flex: 1 1 200px;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 10px;
    background: var(--bg-sunken);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text-faint);
    transition: border-color var(--dur-fast);
  }

  .search:focus-within {
    border-color: var(--accent);
  }

  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    color: var(--text);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 10px;
    font-size: 12px;
    color: var(--text-muted);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
    transition:
      color var(--dur-fast),
      border-color var(--dur-fast),
      background-color var(--dur-fast);
  }

  .chip:hover {
    color: var(--text);
    border-color: var(--line-focus);
  }

  .chip.active {
    background: var(--accent-soft);
    border-color: var(--accent-soft-line);
    color: var(--text);
  }

  .count {
    font-size: 11px;
    color: var(--text-faint);
  }

  .chip.active .count {
    color: var(--accent-text);
  }

  .sort select {
    height: 30px;
    padding: 0 8px;
    font-size: 12px;
    color: var(--text-2);
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
  }

  .summary {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 12px 6px;
    font-size: 12px;
    color: var(--text-faint);
  }

  .grow {
    flex: 1;
  }

  .rows {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }

  .rows > :global(.vr) {
    flex: 1;
    padding: 2px 6px 10px;
  }

  .row {
    display: grid;
    grid-template-columns: 18px minmax(0, 1fr) auto 18px;
    align-items: center;
    gap: 8px;
    height: var(--row-h, 32px);
    padding-right: 12px;
    border-radius: 6px;
    color: var(--text-2);
  }

  .row:hover {
    background: var(--surface-2);
  }

  .row.dim {
    color: var(--text-muted);
  }

  .slot {
    width: 18px;
    height: 18px;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 10.5px;
    font-weight: 700;
    line-height: 1;
    border: 0;
    border-radius: 5px;
    background: var(--accent);
    color: var(--on-accent);
  }

  .slot:hover {
    background: var(--danger);
  }

  .queued {
    color: var(--accent-text);
  }

  .no-check {
    width: 15px;
    height: 15px;
  }

  .pending {
    color: var(--accent-text);
  }

  .clean {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--success);
  }

  .row.danger {
    background: var(--danger-soft);
  }

  input[type="checkbox"] {
    accent-color: var(--accent);
    width: 15px;
    height: 15px;
    margin: 0;
  }

  .folder {
    display: flex;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
  }

  .chev {
    display: flex;
    color: var(--text-faint);
    transition: transform var(--dur-med) var(--ease-out);
  }

  .chev.closed {
    transform: rotate(-90deg);
  }

  .folder-icon {
    display: flex;
    color: var(--accent-text);
  }

  .file {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .file-icon {
    display: flex;
    color: var(--text-faint);
  }

  .file-icon.warn {
    color: var(--danger);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .strong {
    font-weight: 600;
  }

  .struck {
    color: var(--text-muted);
    text-decoration: line-through;
  }

  .meta {
    font-size: 11px;
    color: var(--text-faint);
    white-space: nowrap;
  }

  .note {
    font-size: 11px;
    white-space: nowrap;
  }

  .danger-note {
    color: var(--danger-text);
  }

  .badge {
    font-size: 11px;
    padding: 1px 7px;
    border-radius: var(--radius-xs);
    color: var(--text);
    background: var(--accent-soft);
    white-space: nowrap;
  }

  .st {
    font-size: 11px;
    font-weight: 500;
    text-align: center;
  }

  .st-added,
  .st-untracked,
  .st-copied {
    color: var(--success);
  }

  .st-modified,
  .st-renamed,
  .st-typechanged {
    color: var(--warning);
  }

  .st-deleted,
  .st-conflicted {
    color: var(--danger);
  }

  .empty {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 40px 16px;
    color: var(--text-muted);
  }

  .empty.small {
    padding: 24px;
  }

  .empty-icon {
    width: 40px;
    height: 40px;
    border-radius: 12px;
    display: grid;
    place-items: center;
    color: var(--success);
    background: var(--success-soft);
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
