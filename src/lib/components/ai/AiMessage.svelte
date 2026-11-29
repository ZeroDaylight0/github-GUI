<script lang="ts">
  import { render } from "$lib/ai/markdown";
  import { i18n } from "$lib/i18n/index.svelte";
  import type { ChatItem } from "$lib/stores/ai.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "../Icon.svelte";

  let { item, onretry, onusecommit }: { item: ChatItem; onretry?: () => void; onusecommit: (text: string) => void } = $props();
  const t = $derived(i18n.t.hub);
  const md = $derived(item.role === "assistant" ? render(item.content) : null);
  let copied = $state<number | "all" | null>(null);

  async function copy(text: string, which: number | "all") {
    try {
      await navigator.clipboard.writeText(text);
      copied = which;
      setTimeout(() => (copied = null), 1400);
    } catch {
      /* clipboard blocked */
    }
  }

  function linkClick(e: MouseEvent) {
    const a = (e.target as HTMLElement).closest("a");
    if (!a) return;
    e.preventDefault();
    const href = a.getAttribute("href");
    if (href && /^https?:\/\//.test(href)) void openExternal(href);
  }

  const looksLikeCommit = (lang: string, code: string) => !lang && code.trim().length > 0 && code.trim().split("\n")[0].length <= 100;
</script>

{#if item.role === "user"}
  <div class="msg user">
    <div class="bubble">{item.content}</div>
  </div>
{:else}
  <div class="msg bot" aria-busy={item.streaming}>
    {#if item.reasoning}
      <details class="thinking" open={item.streaming && !item.content}>
        <summary>{item.streaming && !item.content ? t.aiThinking : t.aiThought}</summary>
        <div class="reasoning">{item.reasoning}</div>
      </details>
    {/if}
    {#if md}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="md" onclick={linkClick}>
        {#each md as seg, i (i)}
          {#if seg.kind === "html"}
            {@html seg.html}
          {:else}
            <div class="code">
              <div class="code-bar">
                <span class="lang">{seg.lang || "text"}</span>
                {#if looksLikeCommit(seg.lang, seg.code) && !item.streaming}
                  <button class="mini" onclick={() => onusecommit(seg.code)}><Icon name="check" size={11} />{t.aiUseCommit}</button>
                {/if}
                <button class="mini" onclick={() => copy(seg.code, i)} aria-label={t.aiCopy}>
                  <Icon name={copied === i ? "check" : "copy"} size={11} />{copied === i ? t.copied : t.aiCopy}
                </button>
              </div>
              <pre><code>{seg.code}</code></pre>
            </div>
          {/if}
        {/each}
      </div>
    {/if}
    {#if item.streaming && !item.content && !item.reasoning}
      <div class="dots" aria-label={t.aiThinking}><span></span><span></span><span></span></div>
    {:else if item.streaming}
      <span class="caret" aria-hidden="true"></span>
    {/if}
    {#if item.error}
      <div class="err" role="alert">
        <Icon name="warning" size={13} /><span>{item.error}</span>
        {#if onretry}<button class="mini" onclick={onretry}><Icon name="sync" size={11} />{t.aiRetry}</button>{/if}
      </div>
    {/if}
    {#if !item.streaming && item.content}
      <div class="foot">
        <button class="mini ghost" onclick={() => copy(item.content, "all")}>
          <Icon name={copied === "all" ? "check" : "copy"} size={11} />{copied === "all" ? t.copied : t.aiCopy}
        </button>
        {#if onretry}<button class="mini ghost" onclick={onretry}><Icon name="sync" size={11} />{t.aiRegenerate}</button>{/if}
        {#if item.stopped}<span class="note">{t.aiStopped}</span>{/if}
        {#if item.tokens?.output}<span class="note">{item.tokens.input ?? "?"} → {item.tokens.output} tok</span>{/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .msg {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 13px;
    line-height: 1.55;
  }

  .user {
    align-items: flex-end;
  }

  .bubble {
    max-width: 88%;
    padding: 8px 12px;
    border-radius: 14px 14px 4px 14px;
    background: var(--accent-soft);
    border: 1px solid var(--accent-soft-line, transparent);
    color: var(--text);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .bot {
    color: var(--text-2);
  }

  .md :global(p) {
    margin: 0 0 8px;
  }

  .md :global(p:last-child) {
    margin-bottom: 0;
  }

  .md :global(h3),
  .md :global(h4),
  .md :global(h5),
  .md :global(h6) {
    margin: 10px 0 6px;
    font-size: 13.5px;
    color: var(--text);
  }

  .md :global(ul),
  .md :global(ol) {
    margin: 0 0 8px;
    padding-left: 20px;
  }

  .md :global(li) {
    margin: 2px 0;
  }

  .md :global(code) {
    font-family: var(--font-mono);
    font-size: 12px;
    padding: 1px 5px;
    border-radius: 4px;
    background: var(--bg-sunken);
    color: var(--text);
  }

  .md :global(strong) {
    color: var(--text);
  }

  .md :global(a) {
    color: var(--accent-text);
  }

  .md :global(blockquote) {
    margin: 0 0 8px;
    padding-left: 10px;
    border-left: 2px solid var(--line-strong, var(--line));
    color: var(--text-muted);
  }

  .code {
    margin: 0 0 8px;
    border-radius: var(--radius-md);
    border: 1px solid var(--line);
    background: var(--bg-sunken);
    overflow: hidden;
  }

  .code-bar {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px 4px 10px;
    border-bottom: 1px solid var(--line);
    font-size: 11px;
    color: var(--text-faint);
  }

  .lang {
    flex: 1;
  }

  pre {
    margin: 0;
    padding: 9px 11px;
    overflow-x: auto;
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.5;
    color: var(--text);
    white-space: pre;
  }

  pre code {
    padding: 0;
    background: none;
  }

  .mini {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 22px;
    padding: 0 7px;
    border: 1px solid var(--line);
    border-radius: 6px;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 11px;
  }

  .mini:hover {
    color: var(--text);
    border-color: var(--line-focus, var(--line-strong));
  }

  .mini.ghost {
    border-color: transparent;
    background: transparent;
  }

  .foot {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-left: -7px;
    opacity: 0.75;
  }

  .bot:hover .foot {
    opacity: 1;
  }

  .note {
    font-size: 11px;
    color: var(--text-faint);
    margin-left: 6px;
  }

  .thinking {
    font-size: 12px;
    color: var(--text-faint);
  }

  .thinking summary {
    cursor: pointer;
  }

  .reasoning {
    margin-top: 4px;
    padding-left: 10px;
    border-left: 2px solid var(--line);
    white-space: pre-wrap;
    max-height: 180px;
    overflow: auto;
  }

  .err {
    display: flex;
    align-items: flex-start;
    gap: 7px;
    padding: 8px 10px;
    border-radius: var(--radius-md);
    background: color-mix(in srgb, var(--danger, #e5484d) 12%, transparent);
    color: var(--text-2);
    font-size: 12px;
  }

  .err span {
    flex: 1;
  }

  .err :global(svg) {
    flex: none;
    margin-top: 2px;
    color: var(--danger, #e5484d);
  }

  .caret {
    display: inline-block;
    width: 7px;
    height: 14px;
    margin-top: -4px;
    border-radius: 2px;
    background: var(--accent);
    animation: blink 1s steps(2) infinite;
  }

  .dots {
    display: flex;
    gap: 4px;
    padding: 6px 0;
  }

  .dots span {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--text-faint);
    animation: bounce 1.2s infinite ease-in-out;
  }

  .dots span:nth-child(2) {
    animation-delay: 0.15s;
  }

  .dots span:nth-child(3) {
    animation-delay: 0.3s;
  }

  @keyframes blink {
    to {
      opacity: 0;
    }
  }

  @keyframes bounce {
    0%,
    80%,
    100% {
      transform: translateY(0);
      opacity: 0.5;
    }
    40% {
      transform: translateY(-4px);
      opacity: 1;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .caret,
    .dots span {
      animation: none;
    }
  }
</style>
