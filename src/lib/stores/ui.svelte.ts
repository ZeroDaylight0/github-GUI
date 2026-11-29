export type SettingsSection = "general" | "accounts" | "appearance" | "hotkeys" | "gitCommits" | "sync" | "ai" | "notifications" | "about";

class Ui {
  settingsOpen = $state(false);
  /** Section to show when settings open; the screen reads it once. */
  settingsSection = $state<SettingsSection>("general");
  paletteOpen = $state(false);
  /** Started by `git difftool` or `git mergetool`: a single comparison window. */
  toolMode = $state(false);
  /** A section another part of the UI asked the project view to show. */
  requestedSection = $state<string | null>(null);

  openSettings(section?: SettingsSection) {
    if (section) this.settingsSection = section;
    this.settingsOpen = true;
  }

  closeSettings() {
    this.settingsOpen = false;
  }

  toggleSettings() {
    this.settingsOpen = !this.settingsOpen;
  }
}

export const ui = new Ui();
