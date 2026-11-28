<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type PullDetail } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "./Icon.svelte";

  let { number, onclose, onchange }: { number: number; onclose: () => void; onchange: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let pr = $state<PullDetail | null>(null);
  let error = $state<string | null>(null);
  let file = $state<string | null>(null);
  let comment = $state("");
  let method = $state<"merge" | "squash" | "rebase">("squash");
  let busy = $state(false);

  onMount(async () => {
    try {
      pr = await api.hostingPullDetail(project.repo!.path, number);
      file = pr.files[0]?.path ?? null;
    } catch (e) {
      error = String(e);
    }
  });

  const current = $derived(pr?.files.find((f) => f.path === file) ?? null);

  /** Lines of the patch with their numbers on the old and new side. */
  const rows = $derived.by(() => {
    const out: { l: string; old: number | null; neu: number | null }[] = [];
    let o = 0;
    let n = 0;
    for (const l of current?.patch?.split("\n") ?? []) {
      const m = l.match(/^@@ -(\d+)(?:,\d+)? \+(\d+)/);
      if (m) {
        o = Number(m[1]);
        n = Number(m[2]);
        out.push({ l, old: null, neu: null });
      } else if (l.startsWith("-")) out.push({ l, old: o++, neu: null });
      else if (l.startsWith("+")) out.push({ l, old: null, neu: n++ });
      else out.push({ l, old: o++, neu: n++ });
    }
    return out;
  });

  let commentAt = $state<number | null>(null);
  let lineText = $state("");

  async function sendLineComment(row: { old: number | null; neu: number | null }) {
    const side = row.neu !== null ? "new" : "old";
    const line = (row.neu ?? row.old)!;
    busy = true;
    try {
      await api.hostingLineComment(project.repo!.path, number, file!, line, side, lineText);
      toasts.ok(fmt(t.lineCommentSent, { n: line }));
      lineText = "";
      commentAt = null;
    } catch (e) {
      toasts.error(t.reviewFailed, e);
    } finally {
      busy = false;
    }
  }
  const kind = (l: string) => (l.startsWith("@@") ? "hunk" : l.startsWith("+") ? "add" : l.startsWith("-") ? "del" : "ctx");

  async function review(event: "approve" | "request_changes" | "comment") {
    busy = true;
    try {
      await api.hostingReview(project.repo!.path, number, event, comment);
      toasts.ok(event === "approve" ? t.approved : event === "request_changes" ? t.changesRequested : t.commented);
      comment = "";
    } catch (e) {
      toasts.error(t.reviewFailed, e);
    } finally {
      busy = false;
    }
  }

  async function merge() {
    busy = true;
    try {
      await api.hostingMerge(project.repo!.path, number, method);
      toasts.ok(t.merged);
      onchange();
      onclose();
      void project.fetch(true);
    } catch (e) {
      toasts.error(t.mergeFailed, e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog prd" role="dialog" aria-modal="true" aria-label="#{number}" transition:scale={{ start: 0.98, duration: 160 }}>
    {#if error}
      <div class="error-box">{error}</div>
    {:else if !pr}
      <span class="spinner"></span>
    {:else}
      <div class="head">
        <div class="title">
          <h2>{pr.title} <span class="num mono">#{pr.number}</span></h2>
          <div class="meta">
            <span class="chip" class:ok={pr.state === "open"} class:accent={pr.state === "merged"}>{pr.state}</span>
            <span class="mono">{pr.head} → {pr.base}</span> · {pr.author}
            {#if pr.mergeable === false}<span class="chip bad">{t.hasConflicts}</span>{/if}
          </div>
        </div>
        <button class="btn small" onclick={() => openExternal(pr!.url)}><Icon name="external" size={12} />{t.openOnHost}</button>
        <button class="btn icon small" aria-label={i18n.t.common.cancel} onclick={onclose}><Icon name="close" size={13} /></button>
      </div>
      {#if pr.body}<div class="body">{pr.body}</div>{/if}

      <div class="split">
        <nav class="files">
          {#each pr.files as f (f.path)}
            <button class="f mono" class:on={file === f.path} onclick={() => (file = f.path)}>
              <span class="fname">{f.path}</span><span class="plus">+{f.additions}</span><span class="minus">−{f.deletions}</span>
            </button>
          {/each}
        </nav>
        <div class="diff mono">
          {#if current?.patch}
            {#each rows as r, i (i)}
              <div class="ln {kind(r.l)}" class:commentable={r.old !== null || r.neu !== null}>
                <span class="no">{r.old ?? ""}</span><span class="no">{r.neu ?? ""}</span>
                {#if (r.old !== null || r.neu !== null) && pr.state === "open"}
                  <button class="add-c" aria-label={fmt(t.lineComment, { n: (r.neu ?? r.old)! })} title={fmt(t.lineComment, { n: (r.neu ?? r.old)! })} onclick={() => ((commentAt = i), (lineText = ""))}>+</button>
                {:else}<span class="add-c ph"></span>{/if}
                <span class="code">{r.l || " "}</span>
              </div>
              {#if commentAt === i}
                <form class="line-form" onsubmit={(e) => (e.preventDefault(), sendLineComment(r))}>
                  <!-- svelte-ignore a11y_autofocus -->
                  <textarea class="input" rows="2" autofocus bind:value={lineText} placeholder={fmt(t.lineComment, { n: (r.neu ?? r.old)! })}></textarea>
                  <div class="lf-actions">
                    <button type="button" class="btn small" onclick={() => (commentAt = null)}>{i18n.t.common.cancel}</button>
                    <button class="btn small primary" disabled={busy || !lineText.trim()}>{t.comment}</button>
                  </div>
                </form>
              {/if}
            {/each}
          {:else}
            <div class="note">{i18n.t.advanced.binary}</div>
          {/if}
        </div>
      </div>

      {#if pr.state === "open"}
        <div class="review">
          <textarea class="input" rows="2" placeholder={t.reviewPlaceholder} bind:value={comment}></textarea>
          <div class="actions">
            <button class="btn small" disabled={busy || !comment.trim()} onclick={() => review("comment")}><Icon name="comment" size={12} />{t.comment}</button>
            <button class="btn small" disabled={busy || !comment.trim()} onclick={() => review("request_changes")}><Icon name="warning" size={12} />{t.requestChanges}</button>
            <button class="btn small" disabled={busy} onclick={() => review("approve")}><Icon name="check" size={12} />{t.approve}</button>
            <span class="grow"></span>
            <select class="input sel" bind:value={method} aria-label={t.mergeMethod}>
              <option value="squash">{t.mergeSquash}</option>
              <option value="merge">{t.mergeCommit}</option>
              <option value="rebase">{t.mergeRebase}</option>
            </select>
            <button class="btn primary small" disabled={busy || pr.mergeable === false || pr.draft} onclick={merge}>{t.mergePr}</button>
          </div>
        </div>
      {/if}
    {/if}
  </div>
</div>

<style>
  .prd {
    width: min(1080px, 100%);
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
    font-size: 17px;
  }

  .num {
    color: var(--text-faint);
    font-weight: 400;
  }

  .meta {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    color: var(--text-muted);
    font-size: 12px;
  }

  .body {
    max-height: 110px;
    overflow: auto;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    white-space: pre-wrap;
    color: var(--text-2);
    user-select: text;
  }

  .split {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 280px minmax(0, 1fr);
    gap: 10px;
  }

  .files,
  .diff {
    min-height: 0;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .f {
    display: flex;
    gap: 8px;
    width: 100%;
    padding: 8px 10px;
    border: 0;
    border-bottom: 1px solid var(--line);
    background: transparent;
    color: var(--text-2);
    font-size: 12px;
    text-align: left;
  }

  .f.on {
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

  .plus {
    color: var(--diff-add-text);
  }

  .minus {
    color: var(--diff-del-text);
  }

  .diff {
    padding: 6px 0;
    font-size: 12px;
    line-height: 1.55;
    user-select: text;
  }

  .ln {
    display: flex;
    padding-right: 12px;
    white-space: pre;
  }

  .no {
    width: 40px;
    flex: none;
    padding-right: 8px;
    text-align: right;
    color: var(--text-faint);
    user-select: none;
  }

  .add-c {
    width: 18px;
    height: 18px;
    flex: none;
    margin: 0 6px 0 2px;
    padding: 0;
    border: 0;
    border-radius: 4px;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
    line-height: 1;
    opacity: 0;
    transition: opacity var(--dur-fast);
  }

  .add-c.ph {
    background: transparent;
  }

  .ln.commentable:hover .add-c:not(.ph) {
    opacity: 1;
  }

  .line-form {
    margin: 4px 12px 8px 92px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-family: var(--font-sans);
  }

  .line-form textarea {
    height: auto;
    padding: 8px 10px;
  }

  .lf-actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }

  .ln.add {
    background: var(--diff-add-bg);
    color: var(--diff-add-text);
  }

  .ln.del {
    background: var(--diff-del-bg);
    color: var(--diff-del-text);
  }

  .ln.hunk {
    color: var(--accent-text);
  }

  .note {
    padding: 12px;
    color: var(--text-muted);
  }

  .review {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .review textarea {
    height: auto;
    padding: 8px 10px;
    resize: vertical;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .grow {
    flex: 1;
  }

  .sel {
    width: auto;
    height: 28px;
    font-size: 12px;
  }
</style>
