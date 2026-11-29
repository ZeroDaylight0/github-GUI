<script lang="ts">
  import { highlight, languageOf, withMarks } from "$lib/diff/highlight";
  import type { Range } from "$lib/diff/words";

  /** The code of one diff line: syntax colors, with changed words marked. */
  let { line, path, words }: { line: string; path: string; words?: Range[] } = $props();

  const isCode = $derived(line[0] === "+" || line[0] === "-" || line[0] === " ");
  const pieces = $derived(isCode ? withMarks(highlight(line.slice(1), languageOf(path)), words) : []);
</script>

{#if isCode}{line[0]}{#each pieces as p, i (i)}{#if p.kind || p.mark}<span class={p.kind} class:mark={p.mark}>{p.text}</span>{:else}{p.text}{/if}{/each}{:else}{line || " "}{/if}

<style>
  /* Syntax colors are mixed with the line's own color, so added and removed lines stay readable. */
  .kw {
    color: var(--code-kw);
  }

  .str {
    color: var(--code-str);
  }

  .num {
    color: var(--code-num);
  }

  .com {
    color: var(--text-faint);
    font-style: italic;
  }

  .mark {
    border-radius: 3px;
    background: color-mix(in srgb, currentColor 22%, transparent);
  }
</style>
