<script lang="ts">
  import { onMount } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { api, type Branch } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "./Icon.svelte";

  let { head, onclose, oncreated }: { head: string; onclose: () => void; oncreated: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let branches = $state<Branch[]>([]);
  let base = $state("main");
  let title = $state("");
  let body = $state("");
  let draft = $state(false);
  let busy = $state(false);
  let error = $state<string | null>(null);

  onMount(async () => {
    title = head.replace(/^(feature|feat|fix|hotfix|chore)\//, "").replace(/[-_]/g, " ");
    title = title.charAt(0).toUpperCase() + title.slice(1);
    branches = await api.repoBranches(project.repo!.path).catch(() => []);
    const names = branches.filter((b) => !b.remote).map((b) => b.name);
    base = names.find((n) => n === "main") ?? names.find((n) => n === "master") ?? names.find((n) => n !== head) ?? "main";
  });

  async function submit(e: Event) {
    e.preventDefault();
    busy = true;
    error = null;
    try {
      // The branch must exist on the server before a pull request can point at it.
      if (!project.status?.branch.upstream || (project.status?.branch.ahead ?? 0) > 0) {
        await api.repoPush(project.repo!.path, false, false);
      }
      const url = await api.hostingCreatePull(project.repo!.path, { title, body, head, base, draft });
      toasts.ok(t.pullCreated, url, { label: t.openPage, run: () => openExternal(url) });
      await project.refresh();
      oncreated();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="pr-title" transition:scale={{ start: 0.97, duration: 160 }}><form class="pr-form" onsubmit={submit}>
    <h2 id="pr-title">{t.newPull}</h2>
    <div class="branches mono">
      <span class="chip accent">{head}</span><Icon name="chevronRight" size={13} />
      <select class="input sel" bind:value={base} aria-label={t.baseBranch}>
        {#each branches.filter((b) => !b.remote && b.name !== head) as b (b.name)}<option value={b.name}>{b.name}</option>{/each}
        {#if !branches.some((b) => !b.remote && b.name === base)}<option value={base}>{base}</option>{/if}
      </select>
    </div>
    <label class="field">{t.prTitle}<input bind:value={title} required /></label>
    <label class="field">{t.prBody}<textarea bind:value={body} rows="5"></textarea></label>
    <label class="check-row"><input type="checkbox" bind:checked={draft} />{t.asDraft}</label>
    {#if error}<div class="error-box">{error}</div>{/if}
    <div class="dialog-actions">
      <button type="button" class="btn" onclick={onclose}>{i18n.t.common.cancel}</button>
      <button class="btn primary" disabled={busy || !title.trim()}>{#if busy}<span class="spinner"></span>{/if}{t.createPull}</button>
    </div>
  </form></div>
</div>

<style>
  .pr-form {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .branches {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .sel {
    width: auto;
    min-width: 160px;
    height: 30px;
  }
</style>
