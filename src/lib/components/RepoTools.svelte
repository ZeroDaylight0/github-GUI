<script lang="ts">
  import { onMount } from "svelte";
  import { api, isTauri, type Hook, type JenkinsConfig, type LfsInfo, type ScaleInfo, type ScaleSettings, type LfsLock, type Signing, type SshKey, type Submodule, type Worktree } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { pickFolder } from "$lib/folders";
  import { tip } from "$lib/tooltip";
  import Icon from "./Icon.svelte";
  import StarterFiles, { emptyStarter, hasStarter } from "./StarterFiles.svelte";

  const t = $derived(i18n.t.hub);
  const path = $derived(project.repo!.path);

  let editors = $state<string[]>([]);
  let worktrees = $state<Worktree[]>([]);
  let submodules = $state<Submodule[]>([]);
  let lfs = $state<LfsInfo | null>(null);
  let signing = $state<Signing>({ enabled: false, format: "ssh", key: "" });
  let hooks = $state<Hook[]>([]);
  let keys = $state<SshKey[]>([]);
  let wtBranch = $state("");
  let lfsPattern = $state("");
  let keyAccount = $state(accounts.current?.id ?? "");
  let locks = $state<LfsLock[] | null>(null);
  let locksError = $state<string | null>(null);
  let lockFile = $state("");
  let starter = $state(emptyStarter());
  let scale = $state<ScaleInfo | null>(null);
  let scaleEdit = $state<ScaleSettings | null>(null);
  let folders = $state<string[] | null>(null);
  let sparsePick = $state<string[]>([]);
  let sparseExtra = $state("");
  let jenkins = $state<JenkinsConfig | null>(null);
  let jUrl = $state("");
  let jUser = $state("");
  let jToken = $state("");
  let jBusy = $state(false);

  function setJenkins(c: JenkinsConfig | null) {
    jenkins = c;
    jUrl = c?.url ?? "";
    jUser = c?.user ?? "";
    jToken = "";
  }

  async function saveJenkins(remove = false) {
    jBusy = true;
    try {
      setJenkins(await api.jenkinsConfigure(path, remove ? "" : jUrl.trim(), jUser.trim(), jToken || undefined));
      toasts.ok(remove ? t.jenkinsRemoved : t.jenkinsSaved);
    } catch (e) {
      toasts.error(t.opFailed, e);
    } finally {
      jBusy = false;
    }
  }

  function editable(i: ScaleInfo): ScaleSettings {
    return { fsmonitor: i.fsmonitor, untrackedCache: i.untrackedCache, manyFiles: i.manyFiles, commitGraph: i.commitGraph, maintenance: i.maintenance };
  }

  function setScale(i: ScaleInfo | null) {
    scale = i;
    scaleEdit = i ? editable(i) : null;
    sparsePick = i ? [...i.sparseFolders] : [];
  }

  const scaleDirty = $derived(!!scale && !!scaleEdit && JSON.stringify(editable(scale)) !== JSON.stringify(scaleEdit));

  function recommend() {
    if (!scale || !scaleEdit) return;
    scaleEdit = { fsmonitor: scale.fsmonitorSupported, untrackedCache: true, manyFiles: true, commitGraph: true, maintenance: true };
  }

  async function scaleAct(run: () => Promise<ScaleInfo>, done: string) {
    try {
      setScale(await run());
      toasts.ok(done);
      await project.refresh();
    } catch (e) {
      toasts.error(t.opFailed, e);
    }
  }

  async function loadFolders() {
    try {
      folders = await api.repoFolders(path);
    } catch (e) {
      toasts.error(t.opFailed, e);
    }
  }

  function toggleFolder(f: string, on: boolean) {
    sparsePick = on ? [...sparsePick, f] : sparsePick.filter((x) => x !== f);
  }

  function addSparseExtra() {
    const f = sparseExtra.trim().replace(/^\/+|\/+$/g, "");
    if (f && !sparsePick.includes(f)) sparsePick = [...sparsePick, f];
    sparseExtra = "";
  }

  async function loadLocks() {
    locksError = null;
    try {
      locks = await api.lfsLocks(path);
    } catch (e) {
      locks = [];
      locksError = String(e);
    }
  }

  async function lock(file: string, unlock: boolean, force = false) {
    await act(t.opFailed, () => api.lfsLock(path, file, unlock, force), unlock ? fmt(t.lfsUnlocked, { file }) : fmt(t.lfsLockedOk, { file }));
    await loadLocks();
  }

  async function addStarter() {
    await act(t.opFailed, async () => {
      const res = await api.repoStarterFiles(path, {
        readme: starter.readme ? project.repo!.name : undefined,
        gitignore: starter.gitignore || undefined,
        license: starter.license || undefined,
        author: accounts.current?.login,
      });
      const msg = res.written.length ? fmt(t.starterWritten, { files: res.written.join(", ") }) : t.starterNothing;
      toasts.ok(msg, res.skipped.length ? fmt(t.starterKept, { files: res.skipped.join(", ") }) : undefined);
      starter = emptyStarter();
      await project.refresh();
    });
  }

  const editorNames: Record<string, string> = {
    code: "VS Code",
    cursor: "Cursor",
    codium: "VSCodium",
    idea: "IntelliJ IDEA",
    webstorm: "WebStorm",
    pycharm: "PyCharm",
    rider: "Rider",
    subl: "Sublime Text",
    zed: "Zed",
  };

  async function load() {
    const p = path;
    const safe = <T,>(f: Promise<T>, fallback: T) => f.catch(() => fallback);
    [editors, worktrees, submodules, lfs, signing, hooks, keys] = await Promise.all([
      safe(api.installedEditors(), []),
      safe(api.repoWorktrees(p), []),
      safe(api.repoSubmodules(p), []),
      safe(api.lfsInfo(p), null),
      safe(api.signingGet(p), signing),
      safe(api.repoHooks(p), []),
      safe(api.sshKeys(), []),
    ]);
    setScale(await safe(api.scaleInfo(p), null));
    setJenkins(await safe(api.jenkinsConfig(p), null));
  }

  onMount(load);

  async function act(title: string, run: () => Promise<unknown>, done?: string) {
    try {
      await run();
      if (done) toasts.ok(done);
      await load();
    } catch (e) {
      toasts.error(title, e);
    }
  }

  async function addWorktree() {
    const parent = await pickFolder(t.wtWhere);
    if (!parent || !wtBranch.trim()) return;
    const branch = wtBranch.trim();
    const dir = `${parent}${parent.includes("\\") ? "\\" : "/"}${project.repo!.name}-${branch.replace(/[\\/]/g, "-")}`;
    await act(t.opFailed, () => api.worktreeAdd(path, dir, branch, true), fmt(t.wtAdded, { path: dir }));
    wtBranch = "";
  }

  async function savePatch() {
    const dest = await pickFolder(t.patchWhere);
    if (!dest) return;
    await act(t.opFailed, async () => {
      const files = await api.patchCreate(path, "HEAD", dest);
      toasts.ok(t.patchSaved, files.join("\n"));
    });
  }

  async function applyPatch() {
    let file: string | null = null;
    if (isTauri) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const picked = await open({ multiple: false, filters: [{ name: "Patch", extensions: ["patch", "diff", "mbox", "eml"] }] });
      file = typeof picked === "string" ? picked : null;
    } else {
      file = "demo.patch";
    }
    if (!file) return;
    const f = file;
    await act(t.opFailed, async () => {
      const out = await api.patchApplyFile(path, f);
      toasts.ok(t.patchApplied, out);
      await project.refresh();
      project.revision++;
    });
  }

  async function generateKey(securityKey = false) {
    const who = accounts.current?.login ?? "grafit";
    if (securityKey) toasts.ok(t.touchKey);
    await act(t.opFailed, () => api.sshGenerate(`${who}@grafit`, undefined, securityKey), t.keyCreated);
  }

  async function uploadKey(k: SshKey) {
    if (!keyAccount) return accounts.openDialog();
    await act(t.keyUploadFailed, () => api.hostingAddSshKey(keyAccount, `Grafit ${k.name}`, k.public), t.keyUploaded);
  }
</script>

<div class="tools">
  <section class="card">
    <h3><Icon name="external" size={15} />{t.openIn}</h3>
    <div class="row wrap">
      <button class="btn small" onclick={() => act(t.opFailed, () => api.revealFolder(path))}><Icon name="folder" size={13} />{t.openFolderOs}</button>
      <button class="btn small" onclick={() => act(t.opFailed, () => api.openTerminal(path))}><Icon name="terminal" size={13} />{t.openTerminal}</button>
      {#each editors as e (e)}
        <button class="btn small" onclick={() => act(t.opFailed, () => api.openInEditor(path, e))}>{editorNames[e] ?? e}</button>
      {/each}
    </div>
    {#if !editors.length}<p class="hint">{t.noEditors}</p>{/if}
  </section>

  {#if scale && scaleEdit}
    <section class="card wide" aria-labelledby="scale-title">
      <h3 id="scale-title"><Icon name="zap" size={15} />{t.scaleTitle}</h3>
      <p class="hint">{t.scaleHint}</p>
      <div class="chips">
        <span class="chip">{fmt(t.scaleFiles, { n: scale.trackedFiles.toLocaleString() })}</span>
        {#if scale.partial}<span class="chip">{fmt(t.scalePartial, { filter: scale.partial })}</span>{/if}
        {#if scale.shallow}<span class="chip">{t.scaleShallow}</span>{/if}
      </div>
      {#if scale.large && !scale.commitGraph}<p class="suggest">{fmt(t.scaleSuggest, { n: scale.trackedFiles.toLocaleString() })}</p>{/if}
      <div class="scale-grid">
        <label class="check-row" use:tip={scale.fsmonitorSupported ? t.scaleFsmonitorHint : t.scaleFsmonitorNo}>
          <input type="checkbox" bind:checked={scaleEdit.fsmonitor} disabled={!scale.fsmonitorSupported} />{t.scaleFsmonitor}
        </label>
        <label class="check-row" use:tip={t.scaleUntrackedHint}><input type="checkbox" bind:checked={scaleEdit.untrackedCache} />{t.scaleUntracked}</label>
        <label class="check-row" use:tip={t.scaleManyFilesHint}><input type="checkbox" bind:checked={scaleEdit.manyFiles} />{t.scaleManyFiles}</label>
        <label class="check-row" use:tip={t.scaleCommitGraphHint}><input type="checkbox" bind:checked={scaleEdit.commitGraph} />{t.scaleCommitGraph}</label>
        <label class="check-row" use:tip={t.scaleMaintenanceHint}><input type="checkbox" bind:checked={scaleEdit.maintenance} />{t.scaleMaintenance}</label>
      </div>
      <div class="row wrap">
        <button class="btn small primary" disabled={!scaleDirty} onclick={() => scaleAct(() => api.scaleApply(path, scaleEdit!), t.scaleApplied)}>{t.scaleApply}</button>
        <button class="btn small" onclick={recommend}>{t.scaleRecommended}</button>
        {#if scale.shallow}
          <button class="btn small" onclick={() => scaleAct(() => api.repoUnshallow(path), t.unshallowed)}><Icon name="download" size={12} />{t.unshallow}</button>
        {/if}
      </div>

      <div class="sub-title">{t.sparseTitle}</div>
      <p class="hint">{t.sparseHint}</p>
      <div class="chips">
        {#each sparsePick as f (f)}
          <span class="chip mono">{f}<button class="x" aria-label={t.remove} onclick={() => toggleFolder(f, false)}><Icon name="close" size={9} /></button></span>
        {:else}
          <span class="hint">{t.sparseAll}</span>
        {/each}
      </div>
      {#if folders}
        <div class="folders">
          {#each folders as f (f)}
            <label class="check-row"><input type="checkbox" checked={sparsePick.includes(f)} onchange={(e) => toggleFolder(f, (e.currentTarget as HTMLInputElement).checked)} /><span class="mono">{f}</span></label>
          {/each}
        </div>
      {/if}
      <form class="row" onsubmit={(e) => (e.preventDefault(), addSparseExtra())}>
        <input class="input mono" placeholder="services/api" bind:value={sparseExtra} aria-label={t.sparseTitle} />
        {#if !folders}<button type="button" class="btn small" onclick={loadFolders}>{t.sparseLoad}</button>{/if}
        <button type="button" class="btn small primary" disabled={JSON.stringify(sparsePick) === JSON.stringify(scale.sparseFolders)} onclick={() => scaleAct(() => api.sparseSet(path, sparsePick), t.sparseSaved)}>{t.sparseSave}</button>
      </form>
    </section>
  {/if}

  <section class="card" aria-labelledby="jenkins-title">
    <h3 id="jenkins-title"><Icon name="play" size={15} />{t.jenkinsTitle}{#if jenkins}<span class="chip ok">{t.jenkinsConnected}</span>{/if}</h3>
    <p class="hint">{t.jenkinsHint}</p>
    <form class="stack" onsubmit={(e) => (e.preventDefault(), saveJenkins())}>
      <input class="input mono" inputmode="url" spellcheck="false" placeholder="https://ci.example.com/job/app" bind:value={jUrl} aria-label={t.jenkinsUrl} disabled={jBusy} />
      <div class="row">
        <input class="input" placeholder={t.jenkinsUser} bind:value={jUser} aria-label={t.jenkinsUser} autocomplete="off" disabled={jBusy} />
        <input class="input" type="password" placeholder={t.jenkinsToken} bind:value={jToken} aria-label={t.jenkinsToken} autocomplete="off" disabled={jBusy} />
      </div>
      {#if jenkins?.hasToken}<small class="hint">{t.jenkinsTokenSaved}</small>{/if}
      <div class="row">
        <button class="btn small primary" disabled={jBusy || !jUrl.trim()}>{t.jenkinsSave}</button>
        {#if jenkins}<button type="button" class="btn small" disabled={jBusy} onclick={() => saveJenkins(true)}>{t.jenkinsRemove}</button>{/if}
      </div>
    </form>
  </section>

  <section class="card">
    <h3><Icon name="branch" size={15} />{t.worktrees}</h3>
    <p class="hint">{t.worktreesHint}</p>
    {#each worktrees as w (w.path)}
      <div class="item">
        <span class="main"><b class="mono">{w.branch ?? w.head}</b><small class="mono">{w.path}</small></span>
        {#if w.main}<span class="chip">{t.mainWorktree}</span>{:else}
          <button class="btn small" onclick={() => project.open(w.path)}>{t.open}</button>
          <button class="btn small icon" aria-label={t.remove} use:tip={t.remove} onclick={() => act(t.opFailed, () => api.worktreeRemove(path, w.path, false), t.wtRemoved)}><Icon name="trash" size={12} /></button>
        {/if}
      </div>
    {/each}
    <form class="row" onsubmit={(e) => (e.preventDefault(), addWorktree())}>
      <input class="input mono" placeholder="feature/new-idea" bind:value={wtBranch} aria-label={t.wtBranch} />
      <button class="btn small" disabled={!wtBranch.trim()}><Icon name="plus" size={12} />{t.wtAdd}</button>
    </form>
  </section>

  <section class="card">
    <h3><Icon name="box" size={15} />{t.submodules}</h3>
    {#each submodules as s (s.path)}
      <div class="item">
        <span class="main"><b class="mono">{s.path}</b><small class="mono">{s.oid}{s.describe ? ` · ${s.describe}` : ""}</small></span>
        <span class="chip" class:ok={s.state === "ok"} class:bad={s.state !== "ok"}>{t[`sub_${s.state}` as const]}</span>
      </div>
    {:else}
      <p class="hint">{t.noSubmodules}</p>
    {/each}
    {#if submodules.length}
      <button class="btn small" onclick={() => act(t.opFailed, () => api.submodulesUpdate(path), t.subUpdated)}><Icon name="sync" size={12} />{t.subUpdate}</button>
    {/if}
  </section>

  <section class="card">
    <h3><Icon name="download" size={15} />Git LFS</h3>
    {#if lfs?.installed}
      <p class="hint">{lfs.version}</p>
      <div class="chips">
        {#each lfs.patterns as p (p)}
          <span class="chip mono">{p}<button class="x" aria-label={t.remove} onclick={() => act(t.opFailed, () => api.lfsTrack(path, p, true))}><Icon name="close" size={9} /></button></span>
        {:else}
          <span class="hint">{t.lfsNone}</span>
        {/each}
      </div>
      <form class="row" onsubmit={(e) => (e.preventDefault(), lfsPattern.trim() && act(t.opFailed, () => api.lfsTrack(path, lfsPattern.trim(), false), fmt(t.lfsTracked, { p: lfsPattern.trim() })).then(() => (lfsPattern = "")))}>
        <input class="input mono" placeholder="*.psd" bind:value={lfsPattern} aria-label={t.lfsPattern} />
        <button class="btn small" disabled={!lfsPattern.trim()}>{t.lfsTrack}</button>
        <button type="button" class="btn small" onclick={() => act(t.opFailed, () => api.lfsPull(path), t.lfsPulled)}>{t.lfsPull}</button>
      </form>
      <div class="sub-title">{t.lfsLocks}</div>
      {#if locks === null}
        <button class="btn small" onclick={loadLocks} use:tip={t.lfsLocksHint}><Icon name="lock" size={12} />{t.lfsShowLocks}</button>
      {:else}
        {#each locks as l (l.id)}
          {@const mine = !!accounts.current && l.owner === accounts.current.login}
          <div class="item">
            <span class="main"><b class="mono">{l.path}</b><small>{fmt(t.lfsLockedBy, { who: l.owner })}</small></span>
            {#if mine}
              <button class="btn small" onclick={() => lock(l.path, true)}>{t.lfsUnlock}</button>
            {:else}
              <button class="btn small danger" onclick={() => lock(l.path, true, true)} use:tip={t.lfsForceHint}>{t.lfsForceUnlock}</button>
            {/if}
          </div>
        {:else}
          <p class="hint">{locksError ?? t.lfsNoLocks}</p>
        {/each}
      {/if}
      <form class="row" onsubmit={(e) => (e.preventDefault(), lockFile.trim() && lock(lockFile.trim(), false).then(() => (lockFile = "")))}>
        <input class="input mono" placeholder="design/hero.psd" bind:value={lockFile} aria-label={t.lfsLockFile} />
        <button class="btn small" disabled={!lockFile.trim()}><Icon name="lock" size={12} />{t.lfsLock}</button>
      </form>
    {:else if lfs}
      <p class="hint">{t.lfsMissing}</p>
    {/if}
  </section>

  <section class="card">
    <h3><Icon name="lock" size={15} />{t.signing}</h3>
    <p class="hint">{t.signingHint}</p>
    <label class="check-row"><input type="checkbox" bind:checked={signing.enabled} />{t.signCommits}</label>
    <div class="row">
      <select class="input fmt" bind:value={signing.format} aria-label={t.signFormat}>
        <option value="ssh">SSH</option>
        <option value="openpgp">GPG</option>
        <option value="x509">S/MIME</option>
      </select>
      <input class="input mono" placeholder={signing.format === "ssh" ? "~/.ssh/id_ed25519.pub" : "ABCD1234"} bind:value={signing.key} aria-label={t.signKey} />
      <button class="btn small primary" onclick={() => act(t.opFailed, () => api.signingSet(path, signing), t.signSaved)}>{t.save}</button>
    </div>
  </section>

  <section class="card">
    <h3><Icon name="play" size={15} />{t.hooks}</h3>
    {#each hooks as h (h.name)}
      <label class="check-row item-check">
        <input type="checkbox" checked={h.enabled} onchange={(e) => act(t.opFailed, () => api.hookToggle(path, h.name, (e.currentTarget as HTMLInputElement).checked))} />
        <span class="mono">{h.name}</span>
      </label>
    {:else}
      <p class="hint">{t.noHooks}</p>
    {/each}
    <p class="hint">{t.hooksHint}</p>
  </section>

  <section class="card">
    <h3><Icon name="file" size={15} />{t.patches}</h3>
    <p class="hint">{t.patchesHint}</p>
    <div class="row wrap">
      <button class="btn small" onclick={savePatch}><Icon name="download" size={12} />{t.patchSaveHead}</button>
      <button class="btn small" onclick={applyPatch}><Icon name="upload" size={12} />{t.patchApply}</button>
    </div>
  </section>

  <section class="card">
    <h3><Icon name="file" size={15} />{t.starterFiles}</h3>
    <p class="hint">{t.starterHint}</p>
    <StarterFiles bind:value={starter} />
    <div class="row">
      <button class="btn small primary" disabled={!hasStarter(starter)} onclick={addStarter}><Icon name="plus" size={12} />{t.starterAdd}</button>
    </div>
  </section>

  <section class="card wide">
    <h3><Icon name="key" size={15} />{t.sshKeys}</h3>
    <p class="hint">{t.sshHint}</p>
    {#each keys as k (k.path)}
      <div class="item">
        <span class="main"><b class="mono">{k.name}</b><small class="mono">{k.kind} · {k.comment}</small></span>
        <button class="btn small" onclick={() => navigator.clipboard?.writeText(k.public).then(() => toasts.ok(t.copied))}><Icon name="copy" size={12} />{t.copyKey}</button>
        <button class="btn small" onclick={() => uploadKey(k)} use:tip={t.uploadKeyHint}><Icon name="upload" size={12} />{t.uploadKey}</button>
      </div>
    {:else}
      <p class="hint">{t.noKeys}</p>
    {/each}
    <div class="row">
      {#if accounts.list.length}
        <select class="input acc" bind:value={keyAccount} aria-label={t.account}>
          {#each accounts.list as a (a.id)}<option value={a.id}>{a.login} · {a.host}</option>{/each}
        </select>
      {/if}
      <button class="btn small" onclick={() => generateKey()}><Icon name="plus" size={12} />{t.generateKey}</button>
      <button class="btn small" onclick={() => generateKey(true)} use:tip={t.securityKeyHint}><Icon name="key" size={12} />{t.securityKey}</button>
    </div>
  </section>
</div>

<style>
  .tools {
    flex: 1;
    min-height: 0;
    overflow: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(330px, 1fr));
    gap: 12px;
    align-content: start;
    align-items: start;
  }

  .sub-title {
    margin-top: 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .card {
    display: flex;
    flex-direction: column;
    gap: 9px;
    padding: 14px;
    border-radius: var(--radius-lg);
    background: var(--surface);
    border: 1px solid var(--line);
  }

  .wide {
    grid-column: 1 / -1;
  }

  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0;
    font-size: 14px;
  }

  h3 :global(svg) {
    color: var(--accent-text);
  }

  .hint {
    margin: 0;
    font-size: 12px;
    color: var(--text-faint);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .row .input {
    height: 30px;
    font-size: 12px;
  }

  .stack {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .stack > .input {
    height: 30px;
    font-size: 12px;
  }

  .stack .row .input {
    flex: 1;
    min-width: 0;
  }

  .wrap {
    flex-wrap: wrap;
  }

  .item {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
  }

  .main {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .main small {
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .suggest {
    margin: 0;
    padding: 7px 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    font-size: 12px;
    color: var(--accent-text);
  }

  .scale-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: 6px 14px;
    font-size: 12.5px;
  }

  .folders {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: 4px 12px;
    max-height: 200px;
    overflow: auto;
    padding: 6px 8px;
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    font-size: 12px;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .x {
    display: flex;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
  }

  .fmt {
    width: 100px;
    flex: none;
  }

  .acc {
    width: 220px;
    flex: none;
  }

  .item-check {
    padding: 4px 2px;
  }
</style>
