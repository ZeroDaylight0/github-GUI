<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount, type Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import { i18n } from "$lib/i18n/index.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { ui } from "$lib/stores/ui.svelte";

  let { breadcrumb }: { breadcrumb?: Snippet } = $props();

  const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
  let maximized = $state(false);

  onMount(() => {
    if (!isTauri) return;
    const win = getCurrentWindow();
    let unlisten: (() => void) | undefined;
    win.isMaximized().then((v) => (maximized = v));
    win.onResized(async () => (maximized = await win.isMaximized())).then((u) => (unlisten = u));
    return () => unlisten?.();
  });

  const minimize = () => isTauri && getCurrentWindow().minimize();
  const toggleMaximize = () => isTauri && getCurrentWindow().toggleMaximize();
  const close = () => {
    if (!isTauri) return;
    const win = getCurrentWindow();
    if (settings.closeToTray) win.hide();
    else win.close();
  };
</script>

<header class="titlebar" data-tauri-drag-region>
  <div class="brand" data-tauri-drag-region>
    <Logo />
    <span class="name">{i18n.t.app.name}</span>
  </div>

  {#if breadcrumb}
    <div class="crumbs" data-tauri-drag-region>{@render breadcrumb()}</div>
  {/if}

  <div class="center" data-tauri-drag-region>
    <div class="segmented" role="group" aria-label={i18n.t.mode.label}>
      <button class:active={settings.mode === "simple"} onclick={() => settings.setMode("simple")}>
        {i18n.t.mode.simple}
      </button>
      <button class:active={settings.mode === "advanced"} onclick={() => settings.setMode("advanced")}>
        {i18n.t.mode.advanced}
      </button>
    </div>
  </div>

  <div class="tools">
    <button
      class="tool"
      aria-label={settings.resolvedTheme === "dark" ? i18n.t.theme.light : i18n.t.theme.dark}
      title={settings.resolvedTheme === "dark" ? i18n.t.theme.light : i18n.t.theme.dark}
      onclick={() => settings.toggleTheme()}
    >
      <Icon name={settings.resolvedTheme === "dark" ? "sun" : "moon"} size={15} />
    </button>
    <button class="tool lang" onclick={() => settings.setLocale(i18n.locale === "ru" ? "en" : "ru")}>
      {i18n.locale.toUpperCase()}
    </button>
    <button
      class="tool"
      class:on={ui.settingsOpen}
      aria-label={i18n.t.settings.open}
      title={i18n.t.settings.open}
      onclick={() => ui.toggleSettings()}
    >
      <Icon name="settings" size={15} />
    </button>
  </div>

  <div class="window-controls">
    <button class="wbtn" aria-label={i18n.t.window.minimize} onclick={minimize}>
      <Icon name="minimize" />
    </button>
    <button
      class="wbtn"
      aria-label={maximized ? i18n.t.window.restore : i18n.t.window.maximize}
      onclick={toggleMaximize}
    >
      <Icon name={maximized ? "restore" : "maximize"} size={14} />
    </button>
    <button class="wbtn close" aria-label={i18n.t.window.close} onclick={close}>
      <Icon name="close" />
    </button>
  </div>
</header>

<style>
  .titlebar {
    height: var(--titlebar-h);
    flex: none;
    display: flex;
    align-items: center;
    gap: 14px;
    padding-left: 14px;
    background: var(--bg);
    border-bottom: 1px solid var(--line);
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
  }

  .name {
    font-weight: 700;
    font-size: 14px;
    letter-spacing: 0.02em;
  }

  .crumbs {
    display: flex;
    align-items: center;
    gap: 10px;
    color: var(--text-2);
    min-width: 0;
  }

  .center {
    flex: 1;
    display: flex;
    justify-content: center;
    align-self: stretch;
    align-items: center;
  }

  .segmented {
    position: relative;
    display: flex;
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 2px;
  }

  .segmented button {
    border: 0;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 500;
    padding: 5px 14px;
    border-radius: 6px;
    transition:
      background-color var(--dur-med) var(--ease-out),
      color var(--dur-med) var(--ease-out);
  }

  .segmented button:hover {
    color: var(--text);
  }

  .segmented button.active {
    background: var(--accent-soft);
    color: var(--text);
    font-weight: 600;
  }

  .tools {
    display: flex;
    gap: 6px;
  }

  .tool {
    height: 28px;
    min-width: 28px;
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--text-muted);
    border-radius: var(--radius-sm);
    display: flex;
    align-items: center;
    justify-content: center;
    transition:
      color var(--dur-fast),
      border-color var(--dur-fast);
  }

  .tool:hover {
    color: var(--text);
    border-color: var(--line-focus);
  }

  .tool.on {
    color: var(--accent-text);
    border-color: var(--accent-soft-line);
    background: var(--accent-soft);
  }

  .lang {
    font-size: 11.5px;
    font-weight: 600;
    padding: 0 8px;
  }

  .window-controls {
    display: flex;
    align-self: stretch;
  }

  .wbtn {
    width: 46px;
    border: 0;
    background: transparent;
    color: var(--text-muted);
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background-color var(--dur-fast);
  }

  .wbtn:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .wbtn.close:hover {
    background: var(--danger-strong);
    color: #fff;
  }
</style>
