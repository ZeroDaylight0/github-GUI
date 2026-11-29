<script lang="ts">
  import { api, type RecoveryPoint } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { timeAgo } from "$lib/time";
  import { tip } from "$lib/tooltip";
  import ConfirmDialog from "../ConfirmDialog.svelte";
  import Icon from "../Icon.svelte";
  import Switch from "../settings/Switch.svelte";
  import "./stage.css";

  const s = $derived(i18n.t.stage);
  const path = $derived(project.repo!.path);
  let points = $state<RecoveryPoint[] | null>(null);
  let restoring = $state<RecoveryPoint | null>(null);
  let busy = $state(false);

  async function load() {
    try {
      points = await api.safetyPoints(path);
    } catch (e) {
      points = [];
      toasts.error(i18n.t.hub.opFailed, e);
    }
  }

  $effect(() => {
    void project.revision;
    load();
  });

  const label = (op: string) => (s.op as Record<string, string>)[op] ?? op;

  async function save() {
    busy = true;
    try {
      const id = await api.safetySave(path);
      toasts.ok(id ? s.saved : s.nothingToSave);
      await load();
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    } finally {
      busy = false;
    }
  }

  async function restore(point: RecoveryPoint) {
    let names: string[] = [];
    const ok = await project.op(i18n.t.hub.opFailed, async (p) => (names = await api.safetyRestore(p, point.id)));
    if (ok) toasts.ok(point.branchOnly ? fmt(s.restoredBranches, { names: names.join(", ") }) : s.restored);
    await load();
  }

  async function remove(point: RecoveryPoint) {
    try {
      await api.safetyDelete(path, point.id);
    } catch (e) {
      toasts.error(i18n.t.hub.opFailed, e);
    }
    await load();
  }
</script>

{#if restoring}
  {@const point = restoring}
  <ConfirmDialog
    title={s.restoreTitle}
    text={point.branchOnly ? s.restoreBranchText : fmt(s.restoreText, { branch: point.branch ?? "HEAD" })}
    confirm={s.restore}
    onconfirm={() => restore(point)}
    onclose={() => (restoring = null)}
  />
{/if}

<div class="stage">
  <section class="card">
    <div class="row">
      <h2 class="grow"><Icon name="shield" size={15} />{s.safety}</h2>
      <button class="btn small" disabled={busy} onclick={save}><Icon name="plus" size={12} />{s.saveNow}</button>
    </div>
    <p class="hint">{s.safetyIntro}</p>
    <div class="row">
      <div class="grow">
        <div>{s.safeOps}</div>
        <p class="hint">{s.safeOpsHint}</p>
      </div>
      <Switch label={s.safeOps} checked={settings.safeOps} onchange={(v) => settings.update("safeOps", v)} />
    </div>
  </section>

  {#if points && points.length === 0}
    <section class="card"><p class="hint">{s.noPoints}</p></section>
  {/if}
  {#each points ?? [] as point (point.id)}
    <section class="card point">
      <div class="row">
        <div class="grow">
          <div class="title">{label(point.operation)}</div>
          <p class="hint mono">
            {point.saved.length && point.branchOnly ? point.saved.map(([name]) => name).join(", ") : (point.branch ?? "HEAD")} · {point.head.slice(0, 7)}
            · {timeAgo(point.time)}
          </p>
          {#if point.files && !point.branchOnly}<p class="hint">{fmt(s.uncommittedFiles, { n: point.files })}</p>{/if}
        </div>
        <button class="btn small" onclick={() => (restoring = point)}><Icon name="undo" size={12} />{s.restore}</button>
        <button class="btn small icon" aria-label={s.removePoint} use:tip={s.removePoint} onclick={() => remove(point)}><Icon name="trash" size={12} /></button>
      </div>
    </section>
  {/each}
</div>

<style>
  .title {
    font-weight: 600;
  }
</style>
