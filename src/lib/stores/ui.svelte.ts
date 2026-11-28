class Ui {
  settingsOpen = $state(false);

  openSettings() {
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
