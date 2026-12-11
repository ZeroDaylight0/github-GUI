<script lang="ts">
  import { onMount, tick } from "svelte";
  import { i18n, plural } from "$lib/i18n/index.svelte";
  import { ai } from "$lib/stores/ai.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { draft } from "$lib/stores/commitDraft.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { summary, systemPrompt } from "$lib/ai/context";
  import { tip } from "$lib/tooltip";
  import Icon from "../Icon.svelte";
  import ModelPicker from "./ModelPicker.svelte";
  import AiMessage from "./AiMessage.svelte";

  const t = $derived(i18n.t.hub);
  let text = $state("");
  let input: HTMLTextAreaElement | undefined = $state();
  let scroller: HTMLDivElement | undefined = $state();
  let stick = true;
  let resizing = $state(false);

  const ctx = $derived(summary());
  const label = $derived(ai.preset?.id === "compatible" ? t.aiCompatible : (ai.preset?.label ?? ""));
  const suggestions = $derived([t.aiAskCommit, t.aiAskExplain, t.aiAskReview, t.aiAskUndo]);

  onMount(() => {
    void ai.init();
    input?.focus();
  });

  // Follows the answer while it streams, unless the user scrolled up to read.
  $effect(() => {
    const last = ai.chat.at(-1);
    void last?.content.length;
    void last?.reasoning?.length;
    void ai.chat.length;
    if (stick) void tick().then(() => scroller && (scroller.scrollTop = scroller.scrollHeight));
  });

  function onScroll() {
    if (!scroller) return;
    stick = scroller.scrollHeight - scroller.scrollTop - scroller.clientHeight < 40;
  }

  async function send(message = text) {
    if (!message.trim() || ai.busy) return;
    if (!ai.ready) {
      ui.openSettings("ai");
      return;
    }
    text = "";
    stick = true;
    autosize();
    const system = await systemPrompt(ai.shareContext);
    await ai.send(message, system);
  }

  async function retry() {
    stick = true;
    await ai.retry(await systemPrompt(ai.shareContext));
  }

  function key(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      void send();
    } else if (e.key === "Escape" && ai.busy) {
      e.preventDefault();
      ai.stop();
    }
  }

  function autosize() {
    if (!input) return;
    input.style.height = "auto";
    input.style.height = `${Math.min(200, input.scrollHeight)}px`;
  }

  function useCommit(code: string) {
    draft.suggest(code);
    ui.requestedSection = "changes";
    toasts.ok(t.aiCommitFilled);
  }

  function startResize(e: PointerEvent) {
    const startX = e.clientX;
    const startW = ai.panelWidth;
    resizing = true;
    const move = (ev: PointerEvent) => ai.setPanelWidth(startW + (startX - ev.clientX));
    const up = () => {
      resizing = false;
      ai.commitPanelWidth();
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      window.removeEventListener("pointercancel", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
  }

  function resizeKey(e: KeyboardEvent) {
    const step = e.shiftKey ? 60 : 20;
    if (e.key === "ArrowLeft") ai.setPanelWidth(ai.panelWidth + step);
    else if (e.key === "ArrowRight") ai.setPanelWidth(ai.panelWidth - step);
    else return;
    e.preventDefault();
    ai.commitPanelWidth();
  }
</script>

<aside class="chat" class:resizing style:width="{ai.panelWidth}px" aria-label={t.aiAssistant}>
  <!-- A focusable window splitter (WAI-ARIA separator pattern) -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div
    class="grip"
    role="separator"
    aria-orientation="vertical"
    aria-label={t.aiResize}
    aria-valuenow={ai.panelWidth}
    tabindex="0"
    onpointerdown={startResize}
    onkeydown={resizeKey}
  ></div>

  <header class="head">
    <span class="title"><Icon name="sparkle" size={15} />{t.aiAssistant}</span>
    <span class="grow"></span>
    <button class="hbtn" aria-label={t.aiNewChat} use:tip={t.aiNewChat} disabled={!ai.chat.length} onclick={() => ai.clear()}><Icon name="plus" size={14} /></button>
    <button class="hbtn" aria-label={t.aiOpenSettings} use:tip={t.aiOpenSettings} onclick={() => ui.openSettings("ai")}><Icon name="settings" size={14} /></button>
    <button class="hbtn" aria-label={t.aiClose} use:tip={t.aiClose} onclick={() => ai.togglePanel(false)}><Icon name="close" size={14} /></button>
  </header>

  {#if ai.preset && (ai.hasKey || !ai.preset.needsKey)}
    <div class="model-row">
      <span class="prov">{label}</span>
      <ModelPicker compact models={ai.models} value={ai.model} loading={ai.modelsLoading} onchange={(id) => ai.setModel(id)} />
    </div>
  {/if}

  <div class="log" bind:this={scroller} onscroll={onScroll} aria-live="polite">
    {#if !ai.ready && ai.presets.length}
      <div class="empty">
        <div class="glow"><Icon name="sparkle" size={22} /></div>
        <h3>{t.aiSetupTitle}</h3>
        <p>{t.aiSetupHint}</p>
        <button class="btn primary small" onclick={() => ui.openSettings("ai")}><Icon name="settings" size={13} />{t.aiSetupButton}</button>
      </div>
    {:else if !ai.chat.length}
      <div class="empty">
        <div class="glow"><Icon name="sparkle" size={22} /></div>
        <h3>{t.aiHello}</h3>
        <p>{t.aiHelloHint}</p>
        <div class="sugg">
          {#each suggestions as s (s)}
            <button onclick={() => send(s)}>{s}</button>
          {/each}
        </div>
      </div>
    {:else}
      {#each ai.chat as item, i (item.id)}
        <AiMessage {item} onusecommit={useCommit} onretry={i === ai.chat.length - 1 && item.role === "assistant" && !item.streaming ? retry : undefined} />
      {/each}
    {/if}
  </div>

  <form class="composer" onsubmit={(e) => (e.preventDefault(), send())}>
    {#if ctx}
      <button
        type="button"
        class="ctx"
        class:off={!ai.shareContext}
        aria-pressed={ai.shareContext}
        use:tip={ai.shareContext ? t.aiContextOnHint : t.aiContextOffHint}
        onclick={() => ai.setShareContext(!ai.shareContext)}
      >
        <Icon name="branch" size={11} />
        {#if ai.shareContext}
          {ctx.branch ?? "HEAD"} · {ctx.files ? plural(i18n.t.files.files, ctx.files, i18n.locale) : t.aiClean}
        {:else}
          {t.aiContextOff}
        {/if}
      </button>
    {/if}
    <div class="box">
      <textarea
        bind:this={input}
        bind:value={text}
        rows="1"
        placeholder={ai.ready ? t.aiPlaceholder : t.aiSetupTitle}
        aria-label={t.aiPlaceholder}
        oninput={autosize}
        onkeydown={key}
      ></textarea>
      {#if ai.busy}
        <button type="button" class="send stop" aria-label={t.aiStop} use:tip={t.aiStop} onclick={() => ai.stop()}><Icon name="stop" size={13} /></button>
      {:else}
        <button class="send" aria-label={t.aiSend} disabled={!text.trim()}><Icon name="send" size={14} /></button>
      {/if}
    </div>
    <div class="hint">{t.aiEnterHint}</div>
  </form>
</aside>

<style>
  .chat {
    position: relative;
    flex: none;
    min-width: 0;
    display: flex;
    flex-direction: column;
    background: var(--bg-sunken);
    border-left: 1px solid var(--line);
  }

  .grip {
    position: absolute;
    left: -3px;
    top: 0;
    bottom: 0;
    width: 6px;
    cursor: col-resize;
    z-index: 5;
  }

  .grip:hover,
  .grip:focus-visible,
  .resizing .grip {
    background: color-mix(in srgb, var(--accent) 45%, transparent);
    outline: none;
  }

  .resizing {
    user-select: none;
  }

  .head {
    display: flex;
    align-items: center;
    gap: 2px;
    height: 46px;
    padding: 0 8px 0 14px;
    border-bottom: 1px solid var(--line);
  }

  .title {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-weight: 600;
    font-size: 13px;
    color: var(--text);
  }

  .title :global(svg) {
    color: var(--accent-text);
  }

  .grow {
    flex: 1;
  }

  .hbtn {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-faint);
  }

  .hbtn:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text);
  }

  .hbtn:disabled {
    opacity: 0.4;
  }

  .model-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-bottom: 1px solid var(--line);
  }

  .prov {
    flex: none;
    font-size: 11.5px;
    color: var(--text-faint);
  }

  .log {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 16px;
    padding: 16px 14px;
    scrollbar-gutter: stable;
  }

  .empty {
    margin: auto 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 8px;
    padding: 0 6px;
  }

  .glow {
    width: 46px;
    height: 46px;
    display: grid;
    place-items: center;
    border-radius: 14px;
    background: var(--accent-soft);
    color: var(--accent-text);
    box-shadow: 0 0 32px color-mix(in srgb, var(--accent) 35%, transparent);
  }

  .empty h3 {
    margin: 6px 0 0;
    font-size: 15px;
    color: var(--text);
  }

  .empty p {
    margin: 0 0 6px;
    font-size: 12.5px;
    color: var(--text-muted);
  }

  .sugg {
    display: flex;
    flex-direction: column;
    gap: 6px;
    width: 100%;
  }

  .sugg button {
    padding: 8px 11px;
    border-radius: var(--radius-md);
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--text-2);
    text-align: left;
    font-size: 12.5px;
    transition:
      border-color var(--dur-fast),
      color var(--dur-fast);
  }

  .sugg button:hover {
    border-color: var(--accent-soft-line, var(--line-strong));
    color: var(--text);
  }

  .composer {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 12px 10px;
    border-top: 1px solid var(--line);
  }

  .ctx {
    align-self: flex-start;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    max-width: 100%;
    height: 22px;
    padding: 0 8px;
    border-radius: 11px;
    border: 1px solid var(--accent-soft-line, var(--line));
    background: var(--accent-soft);
    color: var(--text-2);
    font-size: 11px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .ctx.off {
    background: transparent;
    border-color: var(--line);
    color: var(--text-faint);
    text-decoration: line-through;
  }

  .box {
    display: flex;
    align-items: flex-end;
    gap: 6px;
    padding: 6px 6px 6px 11px;
    border-radius: 12px;
    border: 1px solid var(--line-strong, var(--line));
    background: var(--surface);
    transition: border-color var(--dur-fast);
  }

  .box:focus-within {
    border-color: var(--accent);
  }

  textarea {
    flex: 1;
    min-width: 0;
    min-height: 22px;
    max-height: 200px;
    padding: 3px 0;
    border: 0;
    outline: none;
    resize: none;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 13px;
    line-height: 1.45;
  }

  .send {
    flex: none;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: 9px;
    background: var(--accent);
    color: var(--on-accent, #fff);
  }

  .send:disabled {
    opacity: 0.35;
  }

  .send.stop {
    background: var(--surface-2);
    color: var(--text);
    border: 1px solid var(--line-strong, var(--line));
  }

  .hint {
    font-size: 10.5px;
    color: var(--text-faint);
    text-align: right;
  }
</style>
