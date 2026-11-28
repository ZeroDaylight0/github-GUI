<script lang="ts">
  import { onMount } from "svelte";
  import { fly } from "svelte/transition";
  import { getVersion } from "@tauri-apps/api/app";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { api, isTauri, type GitBinary } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { settings, type ThemePref } from "$lib/stores/settings.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import Icon from "./Icon.svelte";

  type Section = "general" | "appearance" | "git" | "notifications" | "about";

  const t = $derived(i18n.t.settings);
  let section = $state<Section>("general");
  let git = $state<GitBinary | null>(null);
  let version = $state("0.1.0");

  const sections: Section[] = ["general", "appearance", "git", "notifications", "about"];

  onMount(async () => {
    if (!isTauri) return;
    git = await api.gitInfo();
    version = await getVersion();
  });

  const themes: { id: ThemePref; label: () => string }[] = [
    { id: "dark", label: () => t.themeDark },
    { id: "light", label: () => t.themeLight },
    { id: "system", label: () => t.themeSystem },
  ];

  const REPO = "https://github.com/ZeroDaylight0/github-GUI";
</script>

<div class="settings" in:fly={{ y: 8, duration: 220 }}>
  <nav class="nav" aria-label={t.title}>
    <button class="back" onclick={() => ui.closeSettings()}>
      <span class="flip"><Icon name="chevronRight" size={14} /></span>{t.back}
    </button>
    <div class="nav-title">{t.title}</div>
    {#each sections as s (s)}
      <button class="nav-item" class:active={section === s} onclick={() => (section = s)}>{t[s]}</button>
    {/each}
  </nav>

  <main class="content">
    {#key section}
      <div class="pane" in:fly={{ y: 6, duration: 180 }}>
        <h1>{t[section]}</h1>

        {#if section === "general"}
          <div class="row">
            <div class="label"><div>{t.language}</div><div class="hint">{t.languageHint}</div></div>
            <div class="seg">
              <button class:on={i18n.locale === "ru"} onclick={() => settings.setLocale("ru")}>Русский</button>
              <button class:on={i18n.locale === "en"} onclick={() => settings.setLocale("en")}>English</button>
            </div>
          </div>
          <div class="row">
            <div class="label"><div>{t.mode}</div><div class="hint">{t.modeHint}</div></div>
            <div class="seg">
              <button class:on={settings.mode === "simple"} onclick={() => settings.setMode("simple")}>{i18n.t.mode.simple}</button>
              <button class:on={settings.mode === "advanced"} onclick={() => settings.setMode("advanced")}>{i18n.t.mode.advanced}</button>
            </div>
          </div>
          <div class="row">
            <div class="label"><div>{t.closeToTray}</div><div class="hint">{t.closeToTrayHint}</div></div>
            <button
              class="switch"
              class:on={settings.closeToTray}
              role="switch"
              aria-checked={settings.closeToTray}
              aria-label={t.closeToTray}
              onclick={() => settings.setCloseToTray(!settings.closeToTray)}
            ><span></span></button>
          </div>
        {:else if section === "appearance"}
          <div class="themes">
            {#each themes as th (th.id)}
              <button class="theme" class:active={settings.theme === th.id} onclick={() => settings.setTheme(th.id)}>
                <span class="preview {th.id}">
                  <span class="pv-bar"></span>
                  <span class="pv-side"></span>
                  <span class="pv-card"></span>
                  <span class="pv-accent"></span>
                </span>
                <span class="theme-name">{th.label()}</span>
              </button>
            {/each}
          </div>
          <p class="soon">{t.customizeSoon}</p>
        {:else if section === "git"}
          {#if git}
            <div class="row">
              <div class="label">{t.gitFound}</div>
              <span class="mono value">{git.version}</span>
            </div>
            <div class="row">
              <div class="label">{t.gitPath}</div>
              <span class="mono value path">{git.path}</span>
            </div>
          {:else}
            <p class="soon">{t.gitMissing}</p>
          {/if}
        {:else if section === "notifications"}
          <p class="soon">{t.notificationsSoon}</p>
        {:else}
          <div class="about">
            <div class="about-name">Grafit</div>
            <div class="row">
              <div class="label">{t.version}</div>
              <span class="mono value">{version}</span>
            </div>
            <div class="row">
              <div class="label">{t.license}</div>
              <button class="link" onclick={() => isTauri && openUrl(REPO)}>{t.source}</button>
            </div>
          </div>
        {/if}
      </div>
    {/key}
  </main>
</div>

<style>
  .settings {
    flex: 1;
    min-width: 0;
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
    padding: 9px 12px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    text-align: left;
    transition: background-color var(--dur-fast);
  }

  .nav-item:hover {
    background: var(--surface-2);
  }

  .nav-item.active {
    background: var(--selected);
    color: var(--text);
    font-weight: 600;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow: auto;
    padding: 28px 32px;
  }

  .pane {
    max-width: 720px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  h1 {
    margin: 0 0 14px;
    font-size: 22px;
    font-weight: 700;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 20px;
    padding: 14px 0;
    border-bottom: 1px solid var(--line);
  }

  .label {
    flex: 1;
    min-width: 0;
    color: var(--text);
  }

  .hint {
    margin-top: 2px;
    font-size: 12px;
    color: var(--text-faint);
  }

  .seg {
    display: flex;
    padding: 2px;
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: 8px;
  }

  .seg button {
    padding: 6px 14px;
    border: 0;
    border-radius: 6px;
    background: transparent;
    color: var(--text-muted);
    font-size: 12.5px;
    transition:
      background-color var(--dur-med) var(--ease-out),
      color var(--dur-med);
  }

  .seg button.on {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }

  .switch {
    position: relative;
    width: 40px;
    height: 22px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--line-strong);
    transition: background-color var(--dur-med) var(--ease-out);
  }

  .switch span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform var(--dur-med) var(--ease-out);
  }

  .switch.on {
    background: var(--accent);
  }

  .switch.on span {
    transform: translateX(18px);
  }

  .themes {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 14px;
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
    position: relative;
    height: 96px;
    border-radius: 8px;
    overflow: hidden;
    background: #0b0910;
  }

  .preview.light {
    background: #f5f3f9;
  }

  .preview.system {
    background: linear-gradient(105deg, #0b0910 50%, #f5f3f9 50%);
  }

  .pv-bar {
    position: absolute;
    inset: 0 0 auto 0;
    height: 12px;
    background: rgb(127 110 160 / 0.18);
  }

  .pv-side {
    position: absolute;
    top: 12px;
    bottom: 0;
    left: 0;
    width: 26%;
    background: rgb(127 110 160 / 0.12);
  }

  .pv-card {
    position: absolute;
    top: 22px;
    left: 34%;
    right: 8%;
    height: 40px;
    border-radius: 5px;
    background: rgb(127 110 160 / 0.22);
  }

  .pv-accent {
    position: absolute;
    bottom: 10px;
    right: 8%;
    width: 30%;
    height: 12px;
    border-radius: 4px;
    background: #7b4cf5;
  }

  .preview.light .pv-accent {
    background: #5b2bc9;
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
    font-size: 12px;
  }

  .path {
    max-width: 60%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    user-select: text;
  }

  .about-name {
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.02em;
    margin-bottom: 6px;
  }

  .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    padding: 0;
  }

  .link:hover {
    text-decoration: underline;
  }
</style>
