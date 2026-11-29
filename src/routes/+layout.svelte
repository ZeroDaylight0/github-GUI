<script lang="ts">
  import "$lib/styles/base.css";
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Toasts from "$lib/components/Toasts.svelte";
  import DragGhost from "$lib/components/DragGhost.svelte";
  import AccountDialog from "$lib/components/AccountDialog.svelte";
  import CommandPalette from "$lib/components/CommandPalette.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { api, isTauri } from "$lib/api";
  import { applyNetwork, checkForUpdate } from "$lib/system";
  import { invoke } from "@tauri-apps/api/core";
  import { settings } from "$lib/stores/settings.svelte";
  import { workspace } from "$lib/stores/workspace.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { i18n } from "$lib/i18n/index.svelte";

  let { children } = $props();
  const hasArt = $derived(
    !!settings.appearance.backgroundImage || !!settings.appearance.backgroundPreset || settings.appearance.glass,
  );

  // Keep the tray menu in the same language as the window.
  $effect(() => {
    const { show, quit } = i18n.t.tray;
    if ("__TAURI_INTERNALS__" in window) {
      invoke("set_tray_labels", { show, quit }).catch(() => {});
    }
  });

  async function startup() {
    settings.applyPolicy(await api.adminPolicy().catch(() => null));
    await applyNetwork();
    accounts.load();
    if (isTauri && settings.checkUpdates && !settings.offline) {
      setTimeout(() => checkForUpdate(false), 4000);
    }
  }

  onMount(() => {
    settings.init();
    workspace.init();
    shortcuts.init();
    startup();
    const off = [
      shortcuts.on("openSettings", () => ui.toggleSettings()),
      shortcuts.on("closeOverlay", () => ui.closeSettings()),
      shortcuts.on("toggleTheme", () => settings.toggleTheme()),
      shortcuts.on("toggleMode", () => settings.setMode(settings.mode === "simple" ? "advanced" : "simple")),
      shortcuts.on("toggleLanguage", () => settings.setLocale(i18n.locale === "ru" ? "en" : "ru")),
      shortcuts.on("palette", () => (ui.paletteOpen = !ui.paletteOpen)),
      shortcuts.on("fetch", () => project.fetch()),
      shortcuts.on("pull", () => project.pull()),
      shortcuts.on("push", () => project.push()),
      shortcuts.on("goHome", () => (ui.closeSettings(), project.close())),
    ];
    // The window starts hidden so it never flashes an unstyled frame.
    if ("__TAURI_INTERNALS__" in window) {
      requestAnimationFrame(() => getCurrentWindow().show());
    }
    return () => off.forEach((f) => f());
  });
</script>

<svelte:window onkeydown={(e) => shortcuts.handle(e)} />

{#snippet art()}
  <div class="bg-image" aria-hidden="true"></div>
  <div class="bg-scrim" aria-hidden="true"></div>
{/snippet}
<div class="app" class:has-image={hasArt}>
  {#if hasArt}{@render art()}{/if}
  <TitleBar />
  <div class="content">
    {@render children()}
  </div>
</div>
<Toasts />
<DragGhost />
{#if accounts.dialogOpen}<AccountDialog />{/if}
{#if ui.paletteOpen}<CommandPalette />{/if}

<style>
  .app {
    position: relative;
    zoom: var(--ui-zoom, 1);
    height: calc(100vh / var(--ui-zoom, 1));
    display: flex;
    flex-direction: column;
    background: var(--bg);
    isolation: isolate;
  }

  .bg-image {
    position: absolute;
    inset: calc(var(--bg-image-blur, 0px) * -2);
    z-index: -1;
    background: var(--bg-image);
    background-size: cover;
    background-position: center;
    background-repeat: no-repeat;
    opacity: var(--bg-image-opacity, 0.35);
    filter: blur(var(--bg-image-blur, 0px));
    pointer-events: none;
  }

  .bg-scrim {
    position: absolute;
    inset: 0;
    z-index: -1;
    background: var(--bg);
    opacity: var(--bg-scrim, 0.35);
    pointer-events: none;
  }

  .app.has-image {
    overflow: hidden;
    background: var(--bg);
  }

  .content {
    flex: 1;
    min-height: 0;
    display: flex;
  }
</style>
