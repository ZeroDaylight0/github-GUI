<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { api, type RebaseCommit, type RebaseStep } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { safety } from "$lib/stores/safety.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import Icon from "./Icon.svelte";

  let { onclose }: { onclose: () => void } = $props();
  const t = $derived(i18n.t.hub);

  type Row = RebaseCommit & { action: RebaseStep["action"]; message: string };

  const upstream = $derived(project.status?.branch.upstream ?? null);
  let count = $state(5);
  let base = $derived(upstream && (project.status?.branch.ahead ?? 0) > 0 ? upstream : `HEAD~${count}`);
  let rows = $state<Row[]>([]);
  let error = $state<string | null>(null);
  let busy = $state(false);
  let dragging = $state<number | null>(null);

  $effect(() => {
    const b = base;
    error = null;
    api.rebaseCommits(project.repo!.path, b).then(
      (list) => (rows = list.map((c) => ({ ...c, action: "pick", message: c.subject }))),
      (e) => ((rows = []), (error = String(e))),
    );
  });

  const actions: { id: RebaseStep["action"]; label: () => string }[] = [
    { id: "pick", label: () => t.rbPick },
    { id: "reword", label: () => t.rbReword },
    { id: "squash", label: () => t.rbSquash },
    { id: "fixup", label: () => t.rbFixup },
    { id: "drop", label: () => t.rbDrop },
  ];

  function move(from: number, to: number) {
    if (to < 0 || to >= rows.length || from === to) return;
    const next = [...rows];
    const [item] = next.splice(from, 1);
    next.splice(to, 0, item);
    rows = next;
  }

  const changed = $derived(rows.some((r, i) => r.action !== "pick" || r.oid !== initialOrder[i]));
  let initialOrder = $state<string[]>([]);
  $effect(() => {
    if (rows.length && initialOrder.length !== rows.length) initialOrder = rows.map((r) => r.oid);
  });

  async function run() {
    busy = true;
    error = null;
    try {
      const steps: RebaseStep[] = rows.map((r) => ({ action: r.action, oid: r.oid, message: r.action === "reword" ? r.message : undefined }));
      if (!(await safety.allow(project.repo!.path, { kind: "rebase", onto: base }))) return;
      await api.rebaseRun(project.repo!.path, base, steps);
      toasts.ok(t.rbDone);
      await project.refresh();
      project.revision++;
      onclose();
    } catch (e) {
      error = String(e);
      await project.refresh();
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog rb" role="dialog" aria-modal="true" aria-labelledby="rb-h" transition:scale={{ start: 0.98, duration: 160 }}>
    <h2 id="rb-h">{t.rbTitle}</h2>
    <p class="muted">{t.rbIntro}</p>
    {#if !(upstream && (project.status?.branch.ahead ?? 0) > 0)}
      <label class="check-row">{t.rbLast}
        <select class="input sel" bind:value={count}>
          {#each [3, 5, 10, 20] as n (n)}<option value={n}>{n}</option>{/each}
        </select>
      </label>
    {:else}
      <p class="muted small">{t.rbSinceUpstream} <span class="mono">{upstream}</span></p>
    {/if}

    <div class="rows">
      {#each rows as r, i (r.oid)}
        <div
          class="row"
          class:drop={r.action === "drop"}
          class:dragging={dragging === i}
          draggable="true"
          role="listitem"
          ondragstart={() => (dragging = i)}
          ondragover={(e) => {
            e.preventDefault();
            if (dragging !== null && dragging !== i) {
              move(dragging, i);
              dragging = i;
            }
          }}
          ondragend={() => (dragging = null)}
          animate:flip={{ duration: 160 }}
        >
          <span class="grip" aria-hidden="true">⋮⋮</span>
          <select class="input act" bind:value={r.action} aria-label={t.rbAction}>
            {#each actions as a (a.id)}<option value={a.id} disabled={i === 0 && (a.id === "squash" || a.id === "fixup")}>{a.label()}</option>{/each}
          </select>
          {#if r.action === "reword"}
            <input class="input msg" bind:value={r.message} aria-label={t.rbNewMessage} />
          {:else}
            <span class="subj">{r.subject}</span>
          {/if}
          <span class="mono oid">{r.oid.slice(0, 7)}</span>
          <span class="arrows">
            <button class="btn icon small" aria-label={t.rbUp} disabled={i === 0} onclick={() => move(i, i - 1)}><span class="up"><Icon name="chevronDown" size={12} /></span></button>
            <button class="btn icon small" aria-label={t.rbDown} disabled={i === rows.length - 1} onclick={() => move(i, i + 1)}><Icon name="chevronDown" size={12} /></button>
          </span>
        </div>
      {:else}
        <div class="empty">{t.rbNothing}</div>
      {/each}
    </div>
    <p class="muted small">{t.rbHint}</p>
    {#if error}<div class="error-box">{error}</div>{/if}
    <div class="dialog-actions">
      <button class="btn" onclick={onclose}>{i18n.t.common.cancel}</button>
      <button class="btn primary" disabled={busy || !changed} onclick={run}>{#if busy}<span class="spinner"></span>{/if}{t.rbApply}</button>
    </div>
  </div>
</div>

<style>
  .rb {
    width: min(760px, 100%);
  }

  .sel {
    width: 80px;
    height: 30px;
  }

  .small {
    font-size: 12px;
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: 4px;
    max-height: 420px;
    overflow: auto;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
    cursor: grab;
  }

  .row.dragging {
    border-color: var(--accent);
    opacity: 0.8;
  }

  .row.drop .subj {
    text-decoration: line-through;
    color: var(--text-faint);
  }

  .grip {
    color: var(--text-faint);
    letter-spacing: -2px;
  }

  .act {
    width: 120px;
    height: 30px;
    flex: none;
  }

  .subj,
  .msg {
    flex: 1;
    min-width: 0;
  }

  .subj {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .msg {
    height: 30px;
  }

  .oid {
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .arrows {
    display: flex;
    gap: 2px;
  }

  .up {
    display: inline-flex;
    transform: rotate(180deg);
  }

  .empty {
    padding: 18px;
    color: var(--text-faint);
  }
</style>
