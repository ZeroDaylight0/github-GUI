<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { i18n } from "$lib/i18n/index.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { settings } from "$lib/stores/settings.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { shortcuts, type ActionId } from "$lib/stores/shortcuts.svelte";
  import { pickFolder } from "$lib/folders";
  import Icon, { type IconName } from "./Icon.svelte";

  interface Cmd {
    id: string;
    label: string;
    icon: IconName;
    hint?: string;
    when?: () => boolean;
    run: () => void;
  }

  const t = $derived(i18n.t.hub);
  const a = $derived(i18n.t.actions);
  const adv = $derived(i18n.t.advanced);
  const inRepo = () => !!project.repo?.isRepo;
  const key = (id: ActionId) => shortcuts.map[id] || undefined;
  const section = (s: string) => () => {
    ui.closeSettings();
    ui.requestedSection = s;
  };

  const commands = $derived<Cmd[]>([
    { id: "open", label: a.openFolder, icon: "folder", hint: key("openFolder"), run: async () => { const p = await pickFolder(); if (p) { ui.closeSettings(); await project.open(p); } } },
    { id: "home", label: t.home, icon: "home", hint: key("goHome"), run: () => (ui.closeSettings(), project.close()) },
    { id: "fetch", label: t.fetch, icon: "fetch", hint: key("fetch"), when: inRepo, run: () => project.fetch() },
    { id: "pull", label: adv.pull, icon: "down", hint: key("pull"), when: inRepo, run: () => project.pull() },
    { id: "push", label: adv.push, icon: "up", hint: key("push"), when: inRepo, run: () => project.push() },
    { id: "changes", label: adv.changes, icon: "file", hint: key("tabChanges"), when: inRepo, run: section("changes") },
    { id: "history", label: adv.history, icon: "history", hint: key("tabHistory"), when: inRepo, run: section("history") },
    { id: "branches", label: adv.branches, icon: "branch", hint: key("tabBranches"), when: inRepo, run: section("branches") },
    { id: "prs", label: adv.prs, icon: "pr", when: inRepo, run: section("prs") },
    { id: "issues", label: adv.issues, icon: "issue", when: inRepo, run: section("issues") },
    { id: "actions", label: adv.actions, icon: "play", when: inRepo, run: section("actions") },
    { id: "releases", label: adv.releases, icon: "tag", when: inRepo, run: section("releases") },
    { id: "log", label: adv.terminal, icon: "terminal", when: inRepo, run: section("terminal") },
    { id: "account", label: t.addAccount, icon: "user", run: () => accounts.openDialog() },
    { id: "accounts", label: t.manageAccounts, icon: "user", run: () => ui.openSettings("accounts") },
    { id: "settings", label: a.openSettings, icon: "settings", hint: key("openSettings"), run: () => ui.openSettings() },
    { id: "theme", label: a.toggleTheme, icon: "moon", hint: key("toggleTheme"), run: () => settings.toggleTheme() },
    { id: "mode", label: a.toggleMode, icon: "box", hint: key("toggleMode"), run: () => settings.setMode(settings.mode === "simple" ? "advanced" : "simple") },
    { id: "lang", label: a.toggleLanguage, icon: "globe", hint: key("toggleLanguage"), run: () => settings.setLocale(i18n.locale === "ru" ? "en" : "ru") },
    ...project.recent.slice(0, 6).map((p) => ({ id: `recent:${p.path}`, label: `${t.openProject}: ${p.name}`, icon: "folder" as IconName, hint: p.branch ?? undefined, run: () => (ui.closeSettings(), project.open(p.path)) })),
  ]);

  let query = $state("");
  let active = $state(0);

  const shown = $derived(
    commands
      .filter((c) => !c.when || c.when())
      .filter((c) => {
        const q = query.trim().toLowerCase();
        if (!q) return true;
        const label = c.label.toLowerCase();
        // Every typed word must appear somewhere: "push br" finds "Push branch".
        return q.split(/\s+/).every((w) => label.includes(w));
      }),
  );

  $effect(() => {
    void query;
    active = 0;
  });

  function close() {
    ui.paletteOpen = false;
  }

  function run(c: Cmd | undefined) {
    if (!c) return;
    close();
    c.run();
  }

  function onKey(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      active = (active + 1) % Math.max(shown.length, 1);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      active = (active - 1 + shown.length) % Math.max(shown.length, 1);
    } else if (e.key === "Enter") {
      e.preventDefault();
      run(shown[active]);
    } else if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      close();
    }
  }
</script>

<div class="backdrop top" transition:fade={{ duration: 120 }} onpointerdown={(e) => e.target === e.currentTarget && close()} role="presentation">
  <div class="palette" role="dialog" aria-modal="true" aria-label={t.palette} transition:fly={{ y: -8, duration: 160 }}>
    <div class="search">
      <Icon name="search" size={15} />
      <!-- svelte-ignore a11y_autofocus -->
      <input
        autofocus
        placeholder={t.paletteHint}
        bind:value={query}
        onkeydown={onKey}
        role="combobox"
        aria-expanded="true"
        aria-controls="palette-list"
        aria-activedescendant={shown[active] ? `cmd-${active}` : undefined}
      />
    </div>
    <div class="items" id="palette-list" role="listbox">
      {#each shown as c, i (c.id)}
        <button id="cmd-{i}" role="option" aria-selected={i === active} class:on={i === active} onpointermove={() => (active = i)} onclick={() => run(c)}>
          <Icon name={c.icon} size={15} />
          <span class="label">{c.label}</span>
          {#if c.hint}<kbd class="mono">{c.hint}</kbd>{/if}
        </button>
      {:else}
        <div class="none">{t.nothing}</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .top {
    place-items: start center;
    padding-top: 12vh;
  }

  .palette {
    width: min(560px, 100%);
    overflow: hidden;
    background: var(--surface);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-xl);
    box-shadow: var(--shadow-pop);
  }

  .search {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 16px;
    border-bottom: 1px solid var(--line);
    color: var(--text-faint);
  }

  .search input {
    flex: 1;
    height: 48px;
    border: 0;
    outline: 0;
    background: transparent;
    font-size: 14px;
    color: var(--text);
  }

  .items {
    max-height: 360px;
    overflow: auto;
    padding: 6px;
  }

  .items button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 9px 12px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-2);
    text-align: left;
  }

  .items button.on {
    background: var(--accent-soft);
    color: var(--text);
  }

  .label {
    flex: 1;
  }

  kbd {
    padding: 2px 6px;
    border-radius: 5px;
    border: 1px solid var(--line-strong);
    font-size: 11px;
    color: var(--text-muted);
  }

  .none {
    padding: 18px;
    text-align: center;
    color: var(--text-faint);
  }
</style>
