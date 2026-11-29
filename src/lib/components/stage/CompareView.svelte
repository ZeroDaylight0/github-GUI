<script lang="ts">
  import { api, type BlobPair } from "$lib/api";
  import { csvRows, decodeText, imageMime, jsonChanges, parseCsv, type CompareKind } from "$lib/diff/structured";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";

  /** Both versions of a picture, a JSON document or a table, compared by content. */
  let { file, kind, oid, oldFile }: { file: string; kind: CompareKind; oid?: string; oldFile?: string } = $props();

  const v = $derived(i18n.t.stage.view);
  let pair = $state.raw<BlobPair | null>(null);
  let error = $state<string | null>(null);
  let swipe = $state(false);
  let split = $state(50);
  const MAX_ROWS = 1000;

  $effect(() => {
    pair = null;
    error = null;
    api.blobPair(project.repo!.path, file, oldFile, oid).then(
      (p) => (pair = p),
      (e) => (error = String(e)),
    );
  });

  // Pictures are only ever shown through <img>, where SVG cannot run scripts.
  const src = (data: string) => `data:${imageMime(file)};base64,${data}`;

  const json = $derived.by(() => {
    if (kind !== "json" || !pair) return null;
    try {
      return jsonChanges(pair.before ? decodeText(pair.before) : "", pair.after ? decodeText(pair.after) : "");
    } catch {
      return "invalid" as const;
    }
  });

  const table = $derived.by(() => {
    if (kind !== "csv" || !pair) return null;
    return csvRows(parseCsv(pair.before ? decodeText(pair.before) : ""), parseCsv(pair.after ? decodeText(pair.after) : ""));
  });
  const changedRows = $derived(table?.map((r, i) => ({ r, n: i + 1 })).filter((x) => x.r.kind !== "same" || x.n === 1) ?? []);
</script>

<div class="compare">
  {#if error}
    <div class="error-box">{error}</div>
  {:else if !pair}
    <span class="spinner"></span>
  {:else if pair.tooLarge}
    <p class="note">{v.tooLarge}</p>
  {:else if kind === "image"}
    {#if pair.before && pair.after}
      <div class="modes">
        <button class="btn small" class:primary={!swipe} onclick={() => (swipe = false)}>{v.sideBySide}</button>
        <button class="btn small" class:primary={swipe} onclick={() => (swipe = true)}>{v.swipe}</button>
      </div>
    {/if}
    {#if swipe && pair.before && pair.after}
      <div class="swipe checker">
        <img src={src(pair.after)} alt={v.after} />
        <img class="over" src={src(pair.before)} alt={v.before} style:clip-path="inset(0 {100 - split}% 0 0)" />
      </div>
      <input type="range" min="0" max="100" bind:value={split} aria-label={v.swipe} />
    {:else}
      <div class="sides">
        {#each [[v.before, pair.before], [v.after, pair.after]] as [title, data] (title)}
          <figure>
            <figcaption>{title}</figcaption>
            {#if data}<div class="checker"><img src={src(data)} alt={title!} /></div>{:else}<p class="note">{v.absent}</p>{/if}
          </figure>
        {/each}
      </div>
    {/if}
  {:else if kind === "json"}
    {#if json === "invalid"}
      <p class="note">{v.invalid}</p>
    {:else if json && json.length === 0}
      <p class="note">{v.noDifference}</p>
    {:else if json}
      <table>
        <thead><tr><th>{v.path}</th><th>{v.before}</th><th>{v.after}</th></tr></thead>
        <tbody>
          {#each json as c (c.path)}
            <tr><td>{c.path}</td><td class:del={c.before !== undefined}>{c.before ?? ""}</td><td class:add={c.after !== undefined}>{c.after ?? ""}</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {:else if table}
    {#if changedRows.every((x) => x.r.kind === "same")}
      <p class="note">{v.noDifference}</p>
    {:else}
      <table>
        <thead><tr><th>{v.row}</th></tr></thead>
        <tbody>
          {#each changedRows.slice(0, MAX_ROWS) as { r, n } (n)}
            {@const cells = r.after ?? r.before ?? []}
            <tr class={r.kind}>
              <td class="n">{n}</td>
              {#each cells as cell, i (i)}
                {@const was = r.before?.[i]}
                <td class:edited={r.kind === "changed" && was !== cell}>
                  {#if r.kind === "changed" && was !== cell && was !== undefined}<s>{was}</s> {/if}{cell}
                </td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/if}
</div>

<style>
  .compare {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 8px 12px;
    font-family: var(--font-sans);
  }

  .modes {
    display: flex;
    gap: 6px;
  }

  .sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 12px;
  }

  figure {
    margin: 0;
    min-width: 0;
  }

  figcaption {
    margin-bottom: 6px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .checker {
    display: grid;
    place-items: center;
    padding: 10px;
    border-radius: var(--radius-md);
    background: repeating-conic-gradient(var(--line) 0 25%, transparent 0 50%) 0 0 / 16px 16px;
  }

  img {
    max-width: 100%;
    max-height: 420px;
  }

  .swipe {
    position: relative;
  }

  .swipe img {
    grid-area: 1 / 1;
  }

  .note {
    margin: 0;
    color: var(--text-muted);
  }

  table {
    border-collapse: collapse;
    font-family: var(--font-mono);
    font-size: 11.5px;
  }

  th,
  td {
    padding: 4px 8px;
    border: 1px solid var(--line);
    text-align: left;
    vertical-align: top;
    white-space: pre-wrap;
    word-break: break-word;
  }

  td.add,
  tr.added td,
  td.edited {
    background: var(--diff-add-bg);
    color: var(--diff-add-text);
  }

  td.del,
  tr.removed td {
    background: var(--diff-del-bg);
    color: var(--diff-del-text);
  }

  .n {
    color: var(--text-faint);
  }
</style>
