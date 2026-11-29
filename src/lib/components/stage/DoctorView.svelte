<script lang="ts">
  import { api, type DoctorFinding, type DoctorReport } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import Icon from "../Icon.svelte";
  import "./stage.css";

  const s = $derived(i18n.t.stage);
  const path = $derived(project.repo!.path);
  let report = $state<DoctorReport | null>(null);
  let busy = $state(false);
  let error = $state<string | null>(null);

  async function check() {
    busy = true;
    error = null;
    try {
      report = await api.doctorRun(path);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  check();

  async function fix(finding: DoctorFinding) {
    busy = true;
    const ok = await project.op(i18n.t.hub.opFailed, (p) => api.doctorFix(p, finding.key), s.fixed);
    busy = false;
    if (ok || report) await check();
  }

  /** Title and explanation of a finding, chosen by the id its key starts with. */
  function text(finding: DoctorFinding): [string, string] {
    const id = finding.key.slice(0, finding.key.indexOf(":"));
    const pair = (s.problems as Record<string, string[]>)[id] ?? [id, ""];
    const vars = { subject: finding.subject };
    return [fmt(pair[0], vars), fmt(pair[1], vars)];
  }

  const checkName = (c: string) => (s.checks as Record<string, string>)[c] ?? c;
</script>

<div class="stage">
  <section class="card">
    <div class="row">
      <h2 class="grow"><Icon name="pulse" size={15} />{s.doctor}</h2>
      <button class="btn small" disabled={busy} onclick={check}>
        {#if busy}<span class="spinner"></span>{:else}<Icon name="sync" size={12} />{/if}{s.checkAgain}
      </button>
    </div>
    <p class="hint">{s.doctorIntro}</p>
    {#if error}<div class="error-box">{error}</div>{/if}
  </section>

  {#if report}
    {#if report.findings.length === 0}
      <section class="card"><div class="row"><Icon name="check" size={15} />{s.allGood}</div></section>
    {/if}
    {#each report.findings as finding (finding.key)}
      {@const [title, why] = text(finding)}
      <section class="card finding {finding.level}">
        <div class="row">
          <span class="chip" class:bad={finding.level === "error"} class:accent={finding.level === "warn"}>{s.level[finding.level]}</span>
          <strong class="grow">{title}</strong>
          <span class="hint">{checkName(finding.check)}</span>
        </div>
        <p class="why">{why}</p>
        {#if finding.commands.length}
          <div class="row">
            <div class="grow">
              <p class="hint">{s.willRun}</p>
              <pre>{finding.commands.join("\n")}</pre>
            </div>
            <button class="btn small primary" disabled={busy} onclick={() => fix(finding)}>{s.fix}</button>
          </div>
        {/if}
      </section>
    {/each}
    {#if report.passed.length}
      <section class="card">
        <p class="hint">{s.passed}</p>
        <div class="row">
          {#each report.passed as c (c)}<span class="chip ok"><Icon name="check" size={11} />{checkName(c)}</span>{/each}
        </div>
      </section>
    {/if}
  {/if}
</div>

<style>
  .why {
    margin: 0;
    font-size: 12.5px;
    color: var(--text-2);
    user-select: text;
  }

  .finding.error {
    border-color: color-mix(in srgb, var(--danger) 45%, var(--line));
  }
</style>
