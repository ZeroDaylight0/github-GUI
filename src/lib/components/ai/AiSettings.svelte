<script lang="ts">
  import { onMount } from "svelte";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { ai } from "$lib/stores/ai.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import { timeAgo } from "$lib/time";
  import Row from "../settings/Row.svelte";
  import Switch from "../settings/Switch.svelte";
  import Icon from "../Icon.svelte";
  import ModelPicker from "./ModelPicker.svelte";

  const t = $derived(i18n.t.hub);
  let key = $state("");
  let reveal = $state(false);
  let saving = $state(false);
  let url = $state("");

  onMount(async () => {
    await ai.init();
    url = ai.baseUrl;
    void ai.refreshModels();
  });

  async function choose(id: string) {
    key = "";
    await ai.setProvider(id);
    url = ai.baseUrl;
  }

  async function saveKey(value: string | null) {
    saving = true;
    try {
      await ai.saveKey(value);
      key = "";
      toasts.ok(value ? t.aiKeySaved : t.aiKeyRemoved);
    } catch (e) {
      toasts.error(t.opFailed, e);
    } finally {
      saving = false;
    }
  }

  async function saveUrl() {
    if (url.trim() !== ai.baseUrl) await ai.setBaseUrl(url);
  }

  const p = $derived(ai.preset);
  const label = $derived(p?.id === "compatible" ? t.aiCompatible : (p?.label ?? ""));
  const status = $derived.by(() => {
    if (!p) return null;
    if (p.needsKey && !ai.hasKey) return { ok: false, text: t.aiNeedKey };
    if (ai.modelsError) return { ok: false, text: ai.modelsError };
    if (!ai.model) return { ok: false, text: t.aiNeedModel };
    return { ok: true, text: fmt(t.aiReady, { provider: label, model: ai.model }) };
  });
</script>

<p class="lead">{t.aiLead}</p>

<h2>{t.aiProvider}</h2>
<div class="providers" role="radiogroup" aria-label={t.aiProvider}>
  {#each ai.presets as pr (pr.id)}
    <button class="provider" role="radio" aria-checked={pr.id === ai.provider} class:active={pr.id === ai.provider} onclick={() => choose(pr.id)}>
      <span class="p-name">{pr.id === "compatible" ? t.aiCompatible : pr.label}</span>
      <span class="p-kind">{pr.needsKey ? t.aiCloud : pr.id === "compatible" ? t.aiAnyServer : t.aiLocal}</span>
    </button>
  {/each}
</div>

{#if p}
  <Row label={t.aiAddress} hint={p.customUrl ? t.aiAddressCustomHint : t.aiAddressFixedHint}>
    {#if p.customUrl}
      <form class="inline" onsubmit={(e) => (e.preventDefault(), saveUrl())}>
        <input class="input mono" placeholder="http://localhost:8080/v1" bind:value={url} onblur={saveUrl} aria-label={t.aiAddress} />
      </form>
    {:else}
      <code class="fixed">{p.baseUrl}</code>
    {/if}
  </Row>

  <Row label={p.needsKey ? t.aiKey : t.aiKeyOptional} hint={t.aiKeyHint}>
    <div class="key">
      {#if ai.hasKey}
        <span class="saved"><Icon name="lock" size={12} />{t.aiKeyStored}</span>
      {/if}
      <form class="inline" onsubmit={(e) => (e.preventDefault(), key.trim() && saveKey(key))}>
        <input
          class="input mono"
          type={reveal ? "text" : "password"}
          autocomplete="off"
          spellcheck="false"
          placeholder={ai.hasKey ? t.aiKeyReplace : t.aiKeyPaste}
          bind:value={key}
          aria-label={t.aiKey}
        />
        <button type="button" class="btn icon small" aria-label={t.aiKeyShow} aria-pressed={reveal} onclick={() => (reveal = !reveal)}><Icon name="eye" size={13} /></button>
        <button class="btn small primary" disabled={!key.trim() || saving}>{t.save}</button>
        {#if ai.hasKey}<button type="button" class="btn small" disabled={saving} onclick={() => saveKey(null)}>{t.remove}</button>{/if}
      </form>
      {#if p.keyUrl}
        <button class="link" onclick={() => openExternal(p.keyUrl!)}><Icon name="external" size={11} />{fmt(t.aiKeyGet, { provider: p.label })}</button>
      {/if}
    </div>
  </Row>

  <Row label={t.aiModel} hint={ai.modelsAt ? fmt(t.aiModelsUpdated, { when: timeAgo(new Date(ai.modelsAt).toISOString()), n: ai.models.length }) : t.aiModelsHint}>
    <div class="model">
      <ModelPicker models={ai.models} value={ai.model} loading={ai.modelsLoading} onchange={(id) => ai.setModel(id)} onrefresh={() => ai.refreshModels(true)} />
    </div>
  </Row>

  <Row label={t.aiShareContext} hint={t.aiShareContextHint}>
    <Switch label={t.aiShareContext} checked={ai.shareContext} onchange={(v) => ai.setShareContext(v)} />
  </Row>

  {#if status}
    <div class="status" class:ok={status.ok} role="status">
      <Icon name={status.ok ? "check" : "info"} size={14} />
      <span>{status.text}</span>
    </div>
  {/if}
{/if}

<style>
  .lead {
    margin: 0 0 18px;
    color: var(--text-muted);
    font-size: 13px;
    max-width: 640px;
  }

  .providers {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 8px;
    margin-bottom: 10px;
  }

  .provider {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--text-2);
    text-align: left;
    transition:
      border-color 0.15s,
      background 0.15s;
  }

  .provider:hover {
    border-color: var(--line-strong, var(--text-faint));
    color: var(--text);
  }

  .provider.active {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 10%, var(--surface));
    color: var(--text);
  }

  .p-name {
    font-weight: 600;
    font-size: 13px;
  }

  .p-kind {
    font-size: 11px;
    color: var(--text-faint);
  }

  .inline {
    display: flex;
    gap: 6px;
    align-items: center;
    width: 100%;
  }

  .inline .input {
    flex: 1;
    min-width: 0;
  }

  .fixed {
    font-size: 12px;
    color: var(--text-muted);
    padding: 6px 9px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    word-break: break-all;
  }

  .key,
  .model {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: 6px;
    width: min(420px, 100%);
  }

  .saved {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: var(--ok, var(--accent-text));
  }

  .link {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 0;
    border: 0;
    background: none;
    color: var(--accent-text);
    font-size: 12px;
  }

  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 16px;
    padding: 10px 12px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-muted);
    font-size: 12.5px;
  }

  .status.ok {
    color: var(--text-2);
  }

  .status.ok :global(svg) {
    color: var(--ok, var(--accent-text));
  }
</style>
