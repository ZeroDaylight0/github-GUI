<script lang="ts">
  import type { SvelteSet } from "svelte/reactivity";
  import { fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import type { CommitPlan, FileChange } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { baseName } from "$lib/git/checks";
  import Icon from "./Icon.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";

  interface Group {
    id: number;
    message: string;
    files: string[];
  }

  let {
    files,
    selected,
    busy = false,
    described = $bindable(false),
    oncommit,
  }: {
    files: FileChange[];
    selected: SvelteSet<string>;
    busy?: boolean;
    /** True once every commit about to be made has a message (drives the step guide). */
    described?: boolean;
    oncommit: (plans: CommitPlan[], push: boolean) => void;
  } = $props();

  const t = $derived(i18n.t.commit);
  const templates = $derived(settings.templates);

  let mode = $state<"single" | "split">(settings.commitMode);
  let messageInput: HTMLInputElement | undefined = $state();
  let message = $state("");
  let description = $state("");
  let groups = $state<Group[]>([]);
  let nextId = 1;
  let dragging = $state<{ path: string; from: number } | null>(null);
  let dropTarget = $state<number | null>(null);

  const selectedList = $derived(files.filter((f) => selected.has(f.path)));

  // Renames need both paths in the commit so the old name is removed too.
  const withOrig = (paths: string[]) => {
    const out = new Set(paths);
    for (const f of files) if (out.has(f.path) && f.origPath) out.add(f.origPath);
    return [...out];
  };

  // Keep split groups in sync with the ticked files: drop unticked, append new ones to the last group.
  $effect(() => {
    if (mode !== "split") return;
    const sel = new Set(selectedList.map((f) => f.path));
    const placed = new Set<string>();
    let next = groups.map((g) => {
      const kept = g.files.filter((p) => sel.has(p));
      kept.forEach((p) => placed.add(p));
      return { ...g, files: kept };
    });
    const missing = [...sel].filter((p) => !placed.has(p));
    if (next.length === 0) next = [{ id: nextId++, message: message || "", files: [] }];
    if (missing.length) next[next.length - 1].files.push(...missing);
    const changed =
      next.length !== groups.length || next.some((g, i) => g.files.join("\0") !== groups[i]?.files.join("\0"));
    if (changed) groups = next;
  });

  function applyTemplate(tpl: string) {
    const rest = message.replace(/^\w+(\(.+?\))?!?:\s*/, "");
    message = `${tpl}: ${rest}`;
  }

  function eachFile() {
    groups = selectedList.map((f) => ({ id: nextId++, message: `update ${baseName(f.path)}`, files: [f.path] }));
  }

  function byFolder() {
    const map = new Map<string, string[]>();
    for (const f of selectedList) {
      const i = f.path.indexOf("/");
      const key = i === -1 ? "." : f.path.slice(0, i);
      map.set(key, [...(map.get(key) ?? []), f.path]);
    }
    groups = [...map].map(([folder, paths]) => ({
      id: nextId++,
      message: folder === "." ? "update root files" : `update ${folder}`,
      files: paths,
    }));
  }

  function addGroup() {
    groups = [...groups, { id: nextId++, message: "", files: [] }];
  }

  function removeGroup(id: number) {
    if (groups.length <= 1) return;
    const idx = groups.findIndex((g) => g.id === id);
    const orphan = groups[idx].files;
    const next = groups.filter((g) => g.id !== id);
    next[Math.max(0, idx - 1)].files.push(...orphan);
    groups = next;
  }

  // Pointer-based drag: native HTML5 drag-and-drop is taken over by the window's file drop.
  function startDrag(e: PointerEvent, path: string, from: number) {
    if (e.button !== 0) return;
    dragging = { path, from };
    const end = () => {
      if (dragging && dropTarget !== null && dropTarget !== dragging.from) {
        const { path: p, from: src } = dragging;
        groups = groups.map((g) => {
          if (g.id === src) return { ...g, files: g.files.filter((x) => x !== p) };
          if (g.id === dropTarget) return { ...g, files: [...g.files, p] };
          return g;
        });
      }
      dragging = null;
      dropTarget = null;
      window.removeEventListener("pointerup", end);
    };
    window.addEventListener("pointerup", end);
  }

  const singleReady = $derived(message.trim().length > 0 && selectedList.length > 0);
  const splitPlans = $derived(groups.filter((g) => g.files.length > 0));
  const splitReady = $derived(splitPlans.length > 0 && splitPlans.every((g) => g.message.trim().length > 0));
  const ready = $derived(!busy && (mode === "single" ? singleReady : splitReady));

  function plans(): CommitPlan[] {
    if (mode === "single") {
      return [{ message, description, files: withOrig(selectedList.map((f) => f.path)) }];
    }
    return splitPlans.map((g) => ({ message: g.message, files: withOrig(g.files) }));
  }

  function submit(push: boolean) {
    if (!ready) return;
    oncommit(plans(), push);
  }

  $effect(() => {
    described = mode === "single" ? message.trim().length > 0 : splitReady;
  });

  // Ctrl+Enter commits; without a message it puts the cursor where the message goes.
  $effect(() =>
    shortcuts.on("commit", () => {
      if (ready) submit(false);
      else if (mode === "single") messageInput?.focus();
    }),
  );

  export function reset() {
    message = "";
    description = "";
    groups = [];
  }
</script>

<section class="panel" aria-label={t.how}>
  <div class="head">
    <div class="title">{t.how}</div>
    <div class="seg" role="group" aria-label={t.modeLabel}>
      <span class="thumb" class:right={mode === "split"}></span>
      <button class:on={mode === "single"} onclick={() => (mode = "single")}>{t.single}</button>
      <button class:on={mode === "split"} onclick={() => (mode = "split")}>{t.split}</button>
    </div>
  </div>

  <div class="body">
    {#if mode === "single"}
      <div class="stack" in:fly={{ y: 6, duration: 180 }}>
        <div class="tpls">
          {#each templates as tpl (tpl)}
            <button class="tpl mono" class:on={message.startsWith(tpl + ":")} onclick={() => applyTemplate(tpl)}>
              {tpl}
            </button>
          {/each}
        </div>
        <label class="field">
          {t.message}
          <input bind:this={messageInput} bind:value={message} placeholder="feat: …" />
        </label>
        <label class="field">
          {t.description}
          <textarea rows="3" bind:value={description}></textarea>
        </label>
        <div class="hint">{fmt(t.willInclude, { n: selectedList.length })}</div>
      </div>
    {:else}
      <div class="stack" in:fly={{ y: 6, duration: 180 }}>
        {#each groups as group, i (group.id)}
          <div
            class="group"
            class:target={dragging && dropTarget === group.id && dragging.from !== group.id}
            role="listitem"
            onpointerenter={() => dragging && (dropTarget = group.id)}
            onpointerleave={() => dragging && dropTarget === group.id && (dropTarget = null)}
            animate:flip={{ duration: 200 }}
          >
            <div class="group-head">
              <span class="mono idx">{i + 1}</span>
              <input
                bind:value={group.message}
                placeholder="feat: …"
                aria-label={fmt(t.groupMessage, { n: i + 1 })}
              />
              {#if groups.length > 1}
                <button class="x" aria-label="×" onclick={() => removeGroup(group.id)}><Icon name="close" size={13} /></button>
              {/if}
            </div>
            <div class="chips">
              {#each group.files as path (path)}
                <button
                  class="file-chip mono"
                  class:lifted={dragging?.path === path}
                  title={path}
                  onpointerdown={(e) => startDrag(e, path, group.id)}
                >
                  {baseName(path)}
                </button>
              {/each}
            </div>
          </div>
        {/each}
        <div class="actions">
          <button class="chip" onclick={addGroup}>{t.newGroup}</button>
          <button class="chip" onclick={eachFile}>{t.eachFile}</button>
          <button class="chip" onclick={byFolder}>{t.byFolder}</button>
        </div>
        <div class="hint">{t.dragHint}</div>
      </div>
    {/if}
  </div>

  <div class="foot">
    <!-- Push arrives with account sign-in; until then the main action is an honest local commit. -->
    <button
      class="primary"
      disabled={!ready}
      title={shortcuts.map.commit ? `${t.commitOnly} (${shortcuts.map.commit})` : t.commitOnly}
      onclick={() => submit(false)}
    >
      <Icon name="check" />
      {mode === "single" ? t.commitOnly : fmt(t.commitN, { n: splitPlans.length })}
    </button>
  </div>
</section>

<style>
  .panel {
    flex: 2 1 340px;
    min-width: 0;
    min-height: 0;
    display: flex;
    flex-direction: column;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .head {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 14px 12px;
    border-bottom: 1px solid var(--line);
  }

  .title {
    font-weight: 600;
  }

  .seg {
    position: relative;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    padding: 3px;
    background: var(--bg-sunken);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .thumb {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 3px;
    width: calc(50% - 3px);
    border-radius: var(--radius-sm);
    background: var(--accent);
    transition: transform var(--dur-slow) var(--ease-out);
  }

  .thumb.right {
    transform: translateX(100%);
  }

  .seg button {
    position: relative;
    padding: 7px 0;
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font-size: 12.5px;
    font-weight: 500;
    transition: color var(--dur-med);
  }

  .seg button.on {
    color: var(--on-accent);
    font-weight: 600;
  }

  .body {
    flex: 1;
    overflow: auto;
    padding: 14px;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .tpls {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .tpl {
    padding: 4px 9px;
    font-size: 11.5px;
    color: var(--text-2);
    background: var(--surface-2);
    border: 1px solid var(--line-strong);
    border-radius: 6px;
    transition:
      border-color var(--dur-fast),
      color var(--dur-fast);
  }

  .tpl:hover,
  .tpl.on {
    border-color: var(--accent);
    color: var(--text);
  }

  .tpl.on {
    background: var(--accent-soft);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .field input,
  .field textarea {
    padding: 0 12px;
    background: var(--bg-sunken);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text);
    font-size: 13.5px;
    outline: 0;
    transition: border-color var(--dur-fast);
  }

  .field input {
    height: 38px;
  }

  .field textarea {
    padding: 10px 12px;
    font-size: 13px;
    resize: none;
  }

  .field input:focus,
  .field textarea:focus {
    border-color: var(--accent);
  }

  .hint {
    font-size: 12px;
    color: var(--text-faint);
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    background: var(--bg-sunken);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    transition:
      border-color var(--dur-fast),
      background-color var(--dur-fast);
  }

  .group.target {
    border-color: var(--accent);
    background: var(--selected);
  }

  .group-head {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .group-head input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    font-weight: 500;
  }

  .idx {
    font-size: 11px;
    color: var(--accent-text);
  }

  .x {
    display: flex;
    padding: 2px;
    border: 0;
    background: transparent;
    color: var(--text-faint);
  }

  .x:hover {
    color: var(--danger);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    min-height: 26px;
  }

  .file-chip {
    padding: 3px 8px;
    font-size: 11.5px;
    color: var(--text-2);
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: 6px;
    cursor: grab;
    touch-action: none;
    transition:
      transform var(--dur-fast) var(--ease-out),
      opacity var(--dur-fast);
  }

  .file-chip.lifted {
    opacity: 0.5;
    transform: scale(0.96);
    cursor: grabbing;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .chip {
    padding: 5px 10px;
    font-size: 12px;
    color: var(--text-muted);
    background: transparent;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-pill);
  }

  .chip:hover {
    color: var(--text);
    border-color: var(--line-focus);
  }

  .foot {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 12px 14px;
    border-top: 1px solid var(--line);
  }

  .primary {
    flex: 1 1 200px;
    height: 42px;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 9px;
    border: 0;
    border-radius: var(--radius-md);
    background: var(--accent);
    color: var(--on-accent);
    font-size: 14px;
    font-weight: 600;
    transition:
      background-color var(--dur-fast),
      opacity var(--dur-fast),
      transform var(--dur-fast);
  }

  .primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .primary:active:not(:disabled) {
    transform: translateY(1px);
  }

  .primary:disabled {
    opacity: 0.45;
    cursor: default;
  }
</style>
