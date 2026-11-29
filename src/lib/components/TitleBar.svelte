<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount, type Snippet } from "svelte";
  import Icon from "./Icon.svelte";
  import Logo from "./Logo.svelte";
  import { i18n } from "$lib/i18n/index.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { accounts, initials } from "$lib/stores/accounts.svelte";
  import { tip } from "$lib/tooltip";
  import RepoTabs from "./RepoTabs.svelte";
  import { api } from "$lib/api";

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
  let menuOpen = $state(false);
  let menuAnchor: HTMLButtonElement | undefined = $state();
  let menuPos = $state({ top: 0, right: 0 });

  function toggleMenu() {
    if (!menuOpen && menuAnchor) {
      const r = menuAnchor.getBoundingClientRect();
      menuPos = { top: r.bottom + 6, right: window.innerWidth - r.right };
    }
    menuOpen = !menuOpen;
  }

  function goHome() {
    ui.closeSettings();
    project.close();
  }

  const atHome = $derived(!project.repo && !ui.settingsOpen);

  const close = () => {
    if (!isTauri) return;
    // git is waiting for this window: closing it ends the diff or merge run.
    if (ui.toolMode) return void api.toolClose();
    const win = getCurrentWindow();
    if (settings.closeToTray) win.hide();
    else win.close();
  };
</script>

<header class="titlebar" data-tauri-drag-region>
  <button class="brand" class:clickable={!atHome} onclick={goHome} use:tip={atHome ? null : i18n.t.hub.homeHint} aria-label={i18n.t.hub.home}>
    <Logo />
    <span class="name">{i18n.t.app.name}</span>
  </button>

  {#if !atHome && !ui.toolMode}
    <button class="tool home" onclick={goHome} use:tip={i18n.t.hub.homeHint}>
      <Icon name="home" size={14} /><span>{i18n.t.hub.home}</span>
    </button>
  {/if}

  {#if !ui.toolMode}<RepoTabs />{/if}

  {#if breadcrumb}
    <div class="crumbs" data-tauri-drag-region>{@render breadcrumb()}</div>
  {/if}

  <div class="center" data-tauri-drag-region>
    {#if project.repo?.isRepo && !ui.settingsOpen}
      <div class="segmented" role="group" aria-label={i18n.t.mode.label}>
        <button class:active={settings.mode === "simple"} onclick={() => settings.setMode("simple")} use:tip={i18n.t.hub.simpleHint}>
          {i18n.t.mode.simple}
        </button>
        <button class:active={settings.mode === "advanced"} onclick={() => settings.setMode("advanced")} use:tip={i18n.t.hub.advancedHint}>
          {i18n.t.mode.advanced}
        </button>
      </div>
    {/if}
  </div>

  <div class="tools">
    <button class="tool account" bind:this={menuAnchor} onclick={toggleMenu} aria-haspopup="menu" aria-expanded={menuOpen} use:tip={menuOpen ? null : i18n.t.hub.accountsHint}>
      {#if accounts.current}
        <span class="av">{initials(accounts.current)}</span><span class="acc-name">{accounts.current.login}</span>
      {:else}
        <Icon name="user" size={14} /><span class="acc-name">{i18n.t.hub.signIn}</span>
      {/if}
    </button>
    <button
      class="tool"
      aria-label={settings.resolvedTheme === "dark" ? i18n.t.theme.light : i18n.t.theme.dark}
      use:tip={settings.resolvedTheme === "dark" ? i18n.t.theme.light : i18n.t.theme.dark}
      onclick={() => settings.toggleTheme()}
    >
      <Icon name={settings.resolvedTheme === "dark" ? "sun" : "moon"} size={15} />
    </button>
    <button class="tool lang" use:tip={i18n.t.hub.langHint} onclick={() => settings.setLocale(i18n.locale === "ru" ? "en" : "ru")}>
      {i18n.locale.toUpperCase()}
    </button>
    <button
      class="tool"
      class:on={ui.settingsOpen}
      aria-label={i18n.t.settings.open}
      use:tip={i18n.t.settings.open}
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

{#if menuOpen}
  <div class="menu-catcher" role="presentation" onpointerdown={() => (menuOpen = false)}></div>
  <div class="menu acc-menu" role="menu" style:top="{menuPos.top}px" style:right="{menuPos.right}px">
    {#each accounts.list as a (a.id)}
      <button role="menuitemradio" aria-checked={a.isDefault} onclick={() => (accounts.setDefault(a.id), (menuOpen = false))}>
        <span class="av">{initials(a)}</span>
        <span class="m-who"><b>{a.login}</b><small>{a.host}</small></span>
        {#if a.isDefault}<Icon name="check" size={13} />{/if}
      </button>
    {/each}
    {#if accounts.list.length}<hr />{/if}
    <button role="menuitem" onclick={() => (accounts.openDialog(), (menuOpen = false))}><Icon name="plus" size={14} />{i18n.t.hub.addAccount}</button>
    <button role="menuitem" onclick={() => (ui.openSettings("accounts"), (menuOpen = false))}><Icon name="settings" size={14} />{i18n.t.hub.manageAccounts}</button>
    <hr />
    <button role="menuitem" onclick={() => (goHome(), (menuOpen = false))}><Icon name="home" size={14} />{i18n.t.hub.home}</button>
  </div>
{/if}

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
    padding: 0;
    border: 0;
    background: transparent;
    cursor: default;
  }

  .brand.clickable {
    cursor: pointer;
  }

  .brand.clickable:hover .name {
    color: var(--accent-text);
  }

  .home {
    gap: 6px;
    padding: 0 10px;
    font-size: 12px;
  }

  .account {
    gap: 7px;
    padding: 0 8px 0 4px;
    font-size: 12px;
    max-width: 180px;
  }

  .acc-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .av {
    width: 20px;
    height: 20px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    font-size: 9.5px;
    font-weight: 700;
    background: var(--accent);
    color: var(--on-accent);
  }

  .menu-catcher {
    position: fixed;
    inset: 0;
    z-index: 599;
  }

  .acc-menu {
    width: 250px;
  }

  .m-who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    line-height: 1.25;
  }

  .m-who small {
    color: var(--text-faint);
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
