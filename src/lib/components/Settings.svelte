<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { getVersion } from "@tauri-apps/api/app";
  import { api, isTauri, type GitBinary } from "$lib/api";
  import { i18n, fmt } from "$lib/i18n/index.svelte";
  import { settings, defaultTemplates, type ThemePref } from "$lib/stores/settings.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { accentPresets, backgroundPresets } from "$lib/theme/appearance";
  import { backgroundPresets as backgroundPresetsArt } from "$lib/theme/backgrounds";
  import Icon, { type IconName } from "./Icon.svelte";
  import Row from "./settings/Row.svelte";
  import Switch from "./settings/Switch.svelte";
  import Segmented from "./settings/Segmented.svelte";
  import Logo from "./Logo.svelte";
  import Slider from "./settings/Slider.svelte";
  import ColorChoice from "./settings/ColorChoice.svelte";
  import HotkeyList from "./settings/HotkeyList.svelte";
  import AccountList from "./AccountList.svelte";
  import AiSettings from "./ai/AiSettings.svelte";
  import { ui as uiStore, type SettingsSection } from "$lib/stores/ui.svelte";
  import { playSound, setCustomSound, customSound, toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import { applyNetwork, checkForUpdate, exportDiagnostics } from "$lib/system";

  let netError = $state<string | null>(null);
  async function setNet(key: "proxy" | "proxyAuth" | "caFile" | "offline", value: string | boolean) {
    settings.update(key, value as never);
    netError = await applyNetwork();
  }
  const lockedNote = (key: string) => (settings.locked.includes(key) ? h.lockedByPolicy : undefined);

  type Section = SettingsSection;

  const t = $derived(i18n.t.settings);
  const a = $derived(settings.appearance);
  let section = $state<Section>(uiStore.settingsSection);
  $effect(() => {
    section = uiStore.settingsSection;
  });
  const h = $derived(i18n.t.hub);
  const title = (id: Section) => (id === "accounts" ? h.accounts : id === "sync" ? h.syncNetwork : id === "ai" ? h.aiTitle : t[id]);
  let soundInput: HTMLInputElement | undefined = $state();
  let hasCustom = $state(customSound() !== null);

  async function pickSound(file: File) {
    if (file.size > 1_500_000) {
      toasts.error(h.soundTooBig, file.name);
      return;
    }
    const reader = new FileReader();
    reader.onload = () => {
      setCustomSound(String(reader.result));
      hasCustom = true;
      settings.update("notifySound", "custom");
      playSound("ok");
    };
    reader.readAsDataURL(file);
  }
  let git = $state<GitBinary | null>(null);
  let version = $state(__APP_VERSION__);
  let newTemplate = $state("");
  let message = $state<{ ok: boolean; text: string } | null>(null);
  let imageInput: HTMLInputElement | undefined = $state();
  let themeInput: HTMLInputElement | undefined = $state();

  const sections: { id: Section; icon: IconName }[] = [
    { id: "general", icon: "settings" },
    { id: "accounts", icon: "user" },
    { id: "appearance", icon: "sun" },
    { id: "hotkeys", icon: "keyboard" },
    { id: "gitCommits", icon: "branch" },
    { id: "sync", icon: "sync" },
    { id: "ai", icon: "sparkle" },
    { id: "notifications", icon: "bell" },
    { id: "about", icon: "info" },
  ];

  let extTools = $state(false);

  onMount(async () => {
    api.toolSetupStatus().then((r) => (extTools = r.difftool && r.mergetool), () => {});
    git = await api.gitInfo();
    if (isTauri) version = await getVersion();
  });

  const themes: { id: ThemePref; label: () => string }[] = [
    { id: "dark", label: () => t.themeDark },
    { id: "light", label: () => t.themeLight },
    { id: "system", label: () => t.themeSystem },
  ];

  const pct = (v: number) => `${Math.round(v * 100)}%`;

  /** Scales the picture down before storing it: a 4K wallpaper would not fit in storage. */
  async function pickImage(file: File) {
    const url = URL.createObjectURL(file);
    try {
      const img = new Image();
      img.src = url;
      await img.decode();
      const max = Math.min(2560, Math.max(window.screen.width, window.screen.height) * (window.devicePixelRatio || 1));
      const k = Math.min(1, max / Math.max(img.width, img.height));
      const canvas = document.createElement("canvas");
      canvas.width = Math.round(img.width * k);
      canvas.height = Math.round(img.height * k);
      canvas.getContext("2d")!.drawImage(img, 0, 0, canvas.width, canvas.height);
      settings.setAppearance({ backgroundImage: canvas.toDataURL("image/webp", 0.82), backgroundPreset: null, imageOpacity: 1 });
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  function exportTheme() {
    const blob = new Blob([settings.exportTheme()], { type: "application/json" });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(blob);
    link.download = "grafit-theme.json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }

  async function importTheme(file: File) {
    try {
      settings.importTheme(await file.text());
      message = { ok: true, text: t.imported };
    } catch {
      message = { ok: false, text: t.importFailed };
    }
  }

  function addTemplate() {
    const v = newTemplate.trim().replace(/:$/, "");
    if (!v || settings.templates.includes(v)) return;
    settings.update("templates", [...settings.templates, v]);
    newTemplate = "";
  }

  const REPO = "https://github.com/ZeroDaylight0/github-GUI";
</script>

<div class="settings" in:fly={{ y: 8, duration: 220 }}>
  <nav class="nav" aria-label={t.title}>
    <button class="back" onclick={() => ui.closeSettings()}>
      <span class="flip"><Icon name="chevronRight" size={14} /></span>{t.back}
    </button>
    <div class="nav-title">{t.title}</div>
    {#each sections as s (s.id)}
      <button class="nav-item" class:active={section === s.id} onclick={() => (section = s.id)}>
        <Icon name={s.icon} size={15} />{title(s.id)}
      </button>
    {/each}
  </nav>

  <main class="content">
    {#key section}
      <div class="pane" in:fly={{ y: 6, duration: 180 }}>
        <h1>{title(section)}</h1>

        {#if section === "general"}
          <Row label={t.language} hint={t.languageHint}>
            <Segmented
              label={t.language}
              value={i18n.locale}
              options={[
                { value: "ru", label: "Русский" },
                { value: "en", label: "English" },
              ]}
              onchange={(v) => settings.setLocale(v)}
            />
          </Row>
          <Row label={t.mode} hint={t.modeHint}>
            <Segmented
              label={t.mode}
              value={settings.mode}
              options={[
                { value: "simple", label: i18n.t.mode.simple },
                { value: "advanced", label: i18n.t.mode.advanced },
              ]}
              onchange={(v) => settings.setMode(v)}
            />
          </Row>
          <Row label={t.showHints} hint={t.showHintsHint}>
            <Switch label={t.showHints} checked={settings.showHints} onchange={(v) => settings.update("showHints", v)} />
          </Row>
          <Row label={t.closeToTray} hint={t.closeToTrayHint}>
            <Switch label={t.closeToTray} checked={settings.closeToTray} onchange={(v) => settings.update("closeToTray", v)} />
          </Row>
          <Row label={h.highContrast} hint={h.highContrastHint}>
            <Switch label={h.highContrast} checked={settings.highContrast} onchange={(v) => settings.update("highContrast", v)} />
          </Row>
          <Row label={t.confirmDangerous} hint={t.confirmDangerousHint}>
            <Switch
              label={t.confirmDangerous}
              checked={settings.confirmDangerous}
              onchange={(v) => settings.update("confirmDangerous", v)}
            />
          </Row>
        {:else if section === "appearance"}
          <h2>{t.theme}</h2>
          <div class="themes">
            {#each themes as th (th.id)}
              <button class="theme" class:active={settings.theme === th.id} onclick={() => settings.setTheme(th.id)}>
                <svg class="preview" viewBox="0 0 200 96" preserveAspectRatio="none" aria-hidden="true">
                  {#if th.id === "system"}
                    <rect width="200" height="96" fill="#0b0910" />
                    <polygon points="110,0 200,0 200,96 80,96" fill="#f5f3f9" />
                  {:else}
                    <rect width="200" height="96" fill={th.id === "light" ? "#f5f3f9" : "#0b0910"} />
                  {/if}
                  <rect width="200" height="12" fill="rgb(127 110 160 / 0.2)" />
                  <rect y="12" width="52" height="84" fill="rgb(127 110 160 / 0.12)" />
                  <rect x="68" y="22" width="116" height="40" rx="5" fill="rgb(127 110 160 / 0.25)" />
                  <rect x="124" y="74" width="60" height="12" rx="4" fill={a.accent ?? (th.id === "light" ? "#5b2bc9" : "#7b4cf5")} />
                </svg>
                <span class="theme-name">{th.label()}</span>
              </button>
            {/each}
          </div>

          <h2>{t.accent}</h2>
          <Row label={t.accent} hint={t.accentHint}>
            <ColorChoice
              label={t.accent}
              value={a.accent}
              presets={accentPresets.map((p) => p.color)}
              themeLabel={t.themeColor}
              customLabel={t.custom}
              onchange={(v) => settings.setAppearance({ accent: v })}
            />
          </Row>
          <Row label={t.danger} hint={t.dangerHint}>
            <ColorChoice
              label={t.danger}
              value={a.danger}
              presets={["#f0475a", "#ff6b3d", "#e5a13a", "#d63384"]}
              themeLabel={t.themeColor}
              customLabel={t.custom}
              onchange={(v) => settings.setAppearance({ danger: v })}
            />
          </Row>
          <Row label={t.background} hint={t.backgroundHint}>
            <ColorChoice
              label={t.background}
              value={a.background}
              presets={backgroundPresets[settings.resolvedTheme]}
              themeLabel={t.themeColor}
              customLabel={t.custom}
              onchange={(v) => settings.setAppearance({ background: v })}
            />
          </Row>

          <h2>{h.looks}</h2>
          <div class="glass-card" class:on={a.glass}>
            <div class="gc-text">
              <div class="gc-title">Liquid Glass</div>
              <div class="gc-hint">{h.glassHint}</div>
            </div>
            <Switch label="Liquid Glass" checked={a.glass} onchange={(v) => settings.setAppearance({ glass: v, backgroundPreset: v && !a.backgroundPreset && !a.backgroundImage ? "aurora" : a.backgroundPreset })} />
          </div>

          <h2>{t.image}</h2>
          <div class="bg-grid">
            <button class="bg-tile none" class:active={!a.backgroundPreset && !a.backgroundImage} onclick={() => settings.setAppearance({ backgroundPreset: null, backgroundImage: null })}>
              <span class="bg-name">{h.bgNone}</span>
            </button>
            {#each backgroundPresetsArt as b (b.id)}
              <button
                class="bg-tile"
                class:active={!a.backgroundImage && a.backgroundPreset === b.id}
                style:background={b[settings.resolvedTheme]}
                onclick={() => settings.setAppearance({ backgroundPreset: b.id, backgroundImage: null })}
              >
                <span class="bg-name">{b.name}</span>
              </button>
            {/each}
            <button class="bg-tile own" class:active={!!a.backgroundImage} style:background-image={a.backgroundImage ? `url("${a.backgroundImage}")` : undefined} onclick={() => imageInput?.click()}>
              <span class="bg-name">{a.backgroundImage ? h.bgOwnChange : h.bgOwn}</span>
            </button>
            <input
              bind:this={imageInput}
              type="file"
              accept="image/png,image/jpeg,image/webp"
              hidden
              onchange={(e) => {
                const f = (e.currentTarget as HTMLInputElement).files?.[0];
                if (f) pickImage(f);
                (e.currentTarget as HTMLInputElement).value = "";
              }}
            />
          </div>
          {#if a.backgroundImage || a.backgroundPreset || a.glass}
            <Row label={h.readability} hint={h.readabilityHint}>
              <Slider label={h.readability} value={a.scrim} min={0} max={0.85} step={0.05} format={pct} onchange={(v) => settings.setAppearance({ scrim: v })} />
            </Row>
            <Row label={t.imageBlur}>
              <Slider label={t.imageBlur} value={a.imageBlur} min={0} max={40} format={(v) => `${v} px`} onchange={(v) => settings.setAppearance({ imageBlur: v })} />
            </Row>
            <Row label={t.panelOpacity} hint={h.panelOpacityHint}>
              <Slider label={t.panelOpacity} value={a.panelOpacity} min={0.3} max={1} step={0.02} format={pct} onchange={(v) => settings.setAppearance({ panelOpacity: v })} />
            </Row>
          {/if}

          <h2>{t.font}</h2>
          <Row label={t.scale}>
            <Slider label={t.scale} value={a.scale} min={0.8} max={1.4} step={0.05} format={pct} onchange={(v) => settings.setAppearance({ scale: v })} />
          </Row>
          <Row label={t.fontSize}>
            <Slider label={t.fontSize} value={a.fontSize} min={11} max={17} format={(v) => `${v} px`} onchange={(v) => settings.setAppearance({ fontSize: v })} />
          </Row>
          <Row label={t.font}>
            <Segmented label={t.font} value={a.font} options={[{ value: "onest", label: "Onest" }, { value: "system", label: t.fontSystem }]} onchange={(v) => settings.setAppearance({ font: v })} />
          </Row>
          <Row label={t.mono}>
            <Segmented label={t.mono} value={a.mono} options={[{ value: "jetbrains", label: "JetBrains Mono" }, { value: "system", label: t.fontSystem }]} onchange={(v) => settings.setAppearance({ mono: v })} />
          </Row>
          <Row label={t.radius}>
            <Slider label={t.radius} value={a.radius} min={0} max={2} step={0.1} format={pct} onchange={(v) => settings.setAppearance({ radius: v })} />
          </Row>
          <Row label={t.density}>
            <Segmented
              label={t.density}
              value={a.density}
              options={[
                { value: "comfortable", label: t.densityComfortable },
                { value: "compact", label: t.densityCompact },
              ]}
              onchange={(v) => settings.setAppearance({ density: v })}
            />
          </Row>
          <Row label={t.motion}>
            <Segmented
              label={t.motion}
              value={a.motion}
              options={[
                { value: "full", label: t.motionFull },
                { value: "reduced", label: t.motionReduced },
                { value: "off", label: t.motionOff },
              ]}
              onchange={(v) => settings.setAppearance({ motion: v })}
            />
          </Row>

          <div class="actions">
            <button class="btn" onclick={exportTheme}>{t.exportTheme}</button>
            <button class="btn" onclick={() => themeInput?.click()}>{t.importTheme}</button>
            <input
              bind:this={themeInput}
              type="file"
              accept="application/json,.json"
              hidden
              onchange={(e) => {
                const f = (e.currentTarget as HTMLInputElement).files?.[0];
                if (f) importTheme(f);
              }}
            />
            <span class="grow"></span>
            <button class="btn danger" onclick={() => settings.resetAppearance()}>{t.resetAppearance}</button>
          </div>
          {#if message}<p class="msg" class:bad={!message.ok}>{message.text}</p>{/if}
        {:else if section === "hotkeys"}
          <HotkeyList />
        {:else if section === "gitCommits"}
          <Row label={t.defaultBranch} hint={t.defaultBranchHint}>
            <input
              class="text mono"
              value={settings.defaultBranch}
              aria-label={t.defaultBranch}
              onchange={(e) => {
                const v = (e.currentTarget as HTMLInputElement).value.trim();
                if (v) settings.update("defaultBranch", v);
              }}
            />
          </Row>
          <Row label={t.autoRefresh} hint={t.autoRefreshHint}>
            <Switch label={t.autoRefresh} checked={settings.autoRefresh} onchange={(v) => (settings.update("autoRefresh", v), project.rewatch())} />
          </Row>
          <Row label={t.showUnchanged} hint={t.showUnchangedHint}>
            <Switch label={t.showUnchanged} checked={settings.showUnchanged} onchange={(v) => settings.update("showUnchanged", v)} />
          </Row>
          <Row label={t.commitMode}>
            <Segmented
              label={t.commitMode}
              value={settings.commitMode}
              options={[
                { value: "single", label: i18n.t.commit.single },
                { value: "split", label: i18n.t.commit.split },
              ]}
              onchange={(v) => settings.update("commitMode", v)}
            />
          </Row>
          <Row label={t.templates} hint={t.templatesHint} wide>
            <div class="tpls">
              {#each settings.templates as tpl (tpl)}
                <span class="tpl mono">
                  {tpl}
                  <button aria-label={i18n.t.common.close} onclick={() => settings.update("templates", settings.templates.filter((x) => x !== tpl))}>
                    <Icon name="close" size={11} />
                  </button>
                </span>
              {/each}
              <form class="add" onsubmit={(e) => (e.preventDefault(), addTemplate())}>
                <input class="text mono small" placeholder={t.addTemplate} bind:value={newTemplate} aria-label={t.addTemplate} />
                <button class="btn" disabled={!newTemplate.trim()}>{t.add}</button>
              </form>
              <button class="link" onclick={() => settings.update("templates", [...defaultTemplates])}>{t.resetHotkeys}</button>
            </div>
          </Row>
          <Row label={h.ticketUrl} hint={h.ticketUrlHint}>
            <input class="text mono" value={settings.ticketUrl} placeholder={"https://jira.company.com/browse/{id}"} aria-label={h.ticketUrl} onchange={(e) => settings.update("ticketUrl", (e.currentTarget as HTMLInputElement).value.trim())} />
          </Row>
          <h2>Git</h2>
          {#if git}
            <Row label={t.gitFound}><span class="mono value">{git.version}</span></Row>
            <Row label={t.gitPath}><span class="mono value path">{git.path}</span></Row>
          {:else}
            <p class="soon">{t.gitMissing}</p>
          {/if}
          <Row label={h.extTools} hint={h.extToolsHint}>
            <Switch
              label={h.extTools}
              checked={extTools}
              onchange={async (v) => {
                try {
                  const r = await api.toolSetup(v);
                  extTools = r.difftool && r.mergetool;
                  toasts.ok(extTools ? h.extToolsOn : h.extToolsOff);
                } catch (e) {
                  toasts.error(h.opFailed, e);
                }
              }}
            />
          </Row>
        {:else if section === "accounts"}
          <p class="soon">{h.accountsIntro}</p>
          <div class="acc-wrap"><AccountList /></div>
          <Row label={h.clientId} hint={h.clientIdSettingsHint}>
            <input
              class="text mono"
              value={settings.githubClientId}
              placeholder="Iv1.…"
              aria-label={h.clientId}
              onchange={(e) => settings.update("githubClientId", (e.currentTarget as HTMLInputElement).value.trim())}
            />
          </Row>
        {:else if section === "sync"}
          <Row label={h.pullMode} hint={h.pullModeHint}>
            <Segmented
              label={h.pullMode}
              value={settings.pullMode}
              options={[
                { value: "ffOnly", label: h.pullFf },
                { value: "merge", label: h.pullMerge },
                { value: "rebase", label: h.pullRebase },
              ]}
              onchange={(v) => settings.update("pullMode", v)}
            />
          </Row>
          <Row label={h.fetchOnOpen} hint={lockedNote("fetchOnOpen") ?? h.fetchOnOpenHint}>
            <Switch label={h.fetchOnOpen} checked={settings.fetchOnOpen} onchange={(v) => settings.update("fetchOnOpen", v)} />
          </Row>
          <Row label={h.autoFetch} hint={lockedNote("autoFetchMinutes") ?? h.autoFetchHint}>
            <Segmented
              label={h.autoFetch}
              value={settings.autoFetchMinutes}
              options={[
                { value: 0, label: h.autoFetchOff },
                { value: 5, label: fmt(h.minutes, { n: 5 }) },
                { value: 15, label: fmt(h.minutes, { n: 15 }) },
                { value: 60, label: fmt(h.minutes, { n: 60 }) },
              ]}
              onchange={(v) => settings.update("autoFetchMinutes", v)}
            />
          </Row>
          <h2>{h.network}</h2>
          <Row label={h.offline} hint={lockedNote("offline") ?? h.offlineHint}>
            <Switch label={h.offline} checked={settings.offline} onchange={(v) => setNet("offline", v)} />
          </Row>
          <Row label={h.proxy} hint={lockedNote("proxy") ?? h.proxyHint}>
            <input class="text mono" value={settings.proxy} placeholder="http://proxy.company.com:3128" aria-label={h.proxy} disabled={settings.locked.includes("proxy")} onchange={(e) => setNet("proxy", (e.currentTarget as HTMLInputElement).value.trim())} />
          </Row>
          <Row label={h.proxyAuth} hint={lockedNote("proxyAuth") ?? h.proxyAuthHint}>
            <select class="text" value={settings.proxyAuth} aria-label={h.proxyAuth} disabled={settings.locked.includes("proxyAuth") || !settings.proxy} onchange={(e) => setNet("proxyAuth", (e.currentTarget as HTMLSelectElement).value)}>
              <option value="">{h.proxyAuthAuto}</option>
              <option value="basic">{h.proxyAuthBasic}</option>
              <option value="ntlm">NTLM</option>
              <option value="negotiate">Kerberos (Negotiate)</option>
            </select>
          </Row>
          <Row label={h.caFile} hint={lockedNote("caFile") ?? h.caFileHint}>
            <input class="text mono" value={settings.caFile} placeholder="C:\certs\company-root.pem" aria-label={h.caFile} disabled={settings.locked.includes("caFile")} onchange={(e) => setNet("caFile", (e.currentTarget as HTMLInputElement).value.trim())} />
          </Row>
          {#if netError}<div class="error-box">{netError}</div>{/if}
        {:else if section === "ai"}
          <AiSettings />
        {:else if section === "notifications"}
          <Row label={h.sound} hint={h.soundHint}>
            <Segmented
              label={h.sound}
              value={settings.notifySound}
              options={[
                { value: "off", label: h.soundOff },
                { value: "soft", label: h.soundSoft },
                { value: "chime", label: h.soundChime },
                { value: "custom", label: h.soundCustom },
              ]}
              onchange={(v) => {
                if (v === "custom" && !hasCustom) soundInput?.click();
                else {
                  settings.update("notifySound", v);
                  playSound("ok");
                }
              }}
            />
          </Row>
          <Row label={h.soundFile} hint={h.soundFileHint}>
            <button class="btn" onclick={() => soundInput?.click()}>{h.chooseSound}</button>
            <input
              bind:this={soundInput}
              type="file"
              accept="audio/*"
              hidden
              onchange={(e) => {
                const f = (e.currentTarget as HTMLInputElement).files?.[0];
                if (f) pickSound(f);
              }}
            />
          </Row>
          <Row label={h.volume}>
            <Slider label={h.volume} min={0} max={1} step={0.05} value={settings.notifyVolume} format={pct} onchange={(v) => settings.update("notifyVolume", v)} />
          </Row>
          <Row label={h.toastTime} hint={h.toastTimeHint}>
            <Slider label={h.toastTime} min={2} max={15} step={1} value={settings.toastSeconds} format={(v) => `${v} s`} onchange={(v) => settings.update("toastSeconds", v)} />
          </Row>
          <Row label={h.testToast}>
            <button class="btn" onclick={() => toasts.ok(h.testToastTitle, h.testToastText)}>{h.testToast}</button>
          </Row>
        {:else}
          <div class="about">
            <div class="about-head">
              <Logo size={44} />
              <div>
                <div class="about-name">Grafit</div>
                <div class="about-version mono">{t.version} {version}</div>
              </div>
            </div>
            <Row label={h.checkUpdates} hint={lockedNote("checkUpdates") ?? h.checkUpdatesHint}>
              <Switch label={h.checkUpdates} checked={settings.checkUpdates} onchange={(v) => settings.update("checkUpdates", v)} />
              <button class="btn" onclick={() => checkForUpdate(true)}>{h.checkNow}</button>
            </Row>
            <Row label={h.diagnostics} hint={h.diagnosticsHint}>
              <button class="btn" onclick={exportDiagnostics}>{h.exportDiagnostics}</button>
            </Row>
            <Row label={t.license}>
              <button class="link" onclick={() => openExternal(REPO)}>{t.source}</button>
            </Row>
          </div>
        {/if}
      </div>
    {/key}
  </main>
</div>

<style>
  .glass-card {
    display: flex;
    align-items: center;
    gap: 16px;
    padding: 16px 18px;
    margin-bottom: 8px;
    border-radius: var(--radius-lg);
    border: 1px solid var(--line-strong);
    background:
      radial-gradient(circle at 15% 20%, color-mix(in srgb, var(--accent) 35%, transparent), transparent 55%),
      radial-gradient(circle at 85% 90%, color-mix(in srgb, #22d3ee 25%, transparent), transparent 55%),
      var(--surface);
  }

  .glass-card.on {
    border-color: var(--accent);
  }

  .gc-text {
    flex: 1;
  }

  .gc-title {
    font-size: 15px;
    font-weight: 700;
  }

  .gc-hint {
    margin-top: 2px;
    color: var(--text-muted);
    font-size: 12.5px;
  }

  .bg-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(118px, 1fr));
    gap: 10px;
    margin-bottom: 10px;
  }

  .bg-tile {
    position: relative;
    height: 74px;
    border: 0;
    border-radius: var(--radius-md);
    background-color: var(--surface-2);
    background-size: cover;
    background-position: center;
    overflow: hidden;
    transition:
      box-shadow var(--dur-fast),
      transform var(--dur-fast);
  }

  .bg-tile:hover {
    transform: translateY(-1px);
  }

  .bg-tile.active {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--accent);
  }

  .bg-tile.none {
    background: repeating-linear-gradient(45deg, var(--surface-2) 0 8px, var(--surface) 8px 16px);
  }

  /* "Your picture" is an empty slot until a picture is chosen, so it keeps a dashed edge. */
  .bg-tile.own {
    border: 2px dashed var(--line-strong);
  }

  .bg-tile.own.active {
    border: 0;
  }

  .bg-name {
    position: absolute;
    left: 6px;
    bottom: 6px;
    padding: 2px 8px;
    border-radius: 999px;
    background: rgb(0 0 0 / 0.45);
    color: #fff;
    font-size: 11px;
    font-weight: 600;
  }

  .acc-wrap {
    max-width: 560px;
    margin: 6px 0 18px;
  }

  .settings {
    flex: 1;
    min-width: 0;
    min-height: 0;
    display: flex;
  }

  .nav {
    width: 236px;
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 14px 10px;
    background: var(--bg-sunken);
    border-right: 1px solid var(--line);
  }

  .back {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 10px;
    padding: 7px 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
  }

  .back:hover {
    color: var(--text);
    background: var(--surface-2);
  }

  .flip {
    display: flex;
    transform: rotate(180deg);
  }

  .nav-title {
    padding: 4px 10px 8px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 12px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
    text-align: left;
    transition: background-color var(--dur-fast);
  }

  .nav-item :global(svg) {
    color: var(--text-faint);
  }

  .nav-item:hover {
    background: var(--surface-2);
  }

  .nav-item.active {
    background: var(--selected);
    color: var(--text);
    font-weight: 600;
  }

  .nav-item.active :global(svg) {
    color: var(--accent-text);
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 28px 32px 48px;
  }

  .pane {
    max-width: 760px;
    display: flex;
    flex-direction: column;
  }

  h1 {
    margin: 0 0 8px;
    font-size: 1.7em;
    font-weight: 700;
  }

  h2 {
    margin: 26px 0 4px;
    font-size: 0.85em;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .themes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
    margin-top: 10px;
  }

  .theme {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 10px;
    border: 1.5px solid var(--line-strong);
    border-radius: var(--radius-lg);
    background: var(--surface);
    color: var(--text-2);
    transition:
      border-color var(--dur-med),
      transform var(--dur-med) var(--ease-out);
  }

  .theme:hover {
    transform: translateY(-2px);
  }

  .theme.active {
    border-color: var(--accent);
    color: var(--text);
  }

  .theme-name {
    font-weight: 600;
  }

  .preview {
    display: block;
    width: 100%;
    height: 96px;
    border-radius: var(--radius-sm);
  }


  .btn {
    padding: 7px 14px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--surface);
    color: var(--text-2);
    transition: border-color var(--dur-fast);
  }

  .btn:hover:not(:disabled) {
    border-color: var(--line-focus);
  }

  .btn:disabled {
    opacity: 0.5;
  }

  .btn.danger:hover {
    border-color: var(--danger);
    color: var(--danger-text);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 24px;
  }

  .grow {
    flex: 1;
  }

  .msg {
    color: var(--success);
  }

  .msg.bad {
    color: var(--danger-text);
  }

  .text {
    height: 34px;
    width: 200px;
    padding: 0 10px;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background: var(--bg-sunken);
    color: var(--text);
    outline: 0;
  }

  .text:focus {
    border-color: var(--accent);
  }

  .text.small {
    width: 150px;
  }

  .tpls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .tpl {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 4px 6px 4px 10px;
    font-size: 0.9em;
    border: 1px solid var(--line-strong);
    border-radius: 6px;
    background: var(--surface-2);
  }

  .tpl button {
    display: flex;
    padding: 2px;
    border: 0;
    border-radius: 4px;
    background: transparent;
    color: var(--text-faint);
  }

  .tpl button:hover {
    color: var(--danger);
  }

  .add {
    display: flex;
    gap: 6px;
  }

  .soon {
    margin: 18px 0 0;
    padding: 14px 16px;
    border: 1px dashed var(--accent-soft-line);
    border-radius: var(--radius-md);
    background: var(--surface-2);
    color: var(--text-muted);
  }

  .value {
    color: var(--text-2);
    font-size: 0.92em;
  }

  .path {
    max-width: 420px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }

  .about-head {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 4px 0 14px;
  }

  .about-name {
    font-size: 1.6em;
    font-weight: 700;
    letter-spacing: -0.02em;
    line-height: 1.15;
  }

  .about-version {
    font-size: 12px;
    color: var(--text-muted);
  }

  .link {
    padding: 0;
    border: 0;
    background: transparent;
    color: var(--accent-text);
  }

  .link:hover {
    text-decoration: underline;
  }
</style>
