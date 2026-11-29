import { api, type Account } from "$lib/api";

class Accounts {
  list = $state<Account[]>([]);
  loaded = $state(false);
  /** The add-account dialog is open. */
  dialogOpen = $state(false);

  readonly current = $derived(this.list.find((a) => a.isDefault) ?? this.list[0] ?? null);

  async load() {
    try {
      this.list = await api.accountsList();
    } catch {
      this.list = [];
    } finally {
      this.loaded = true;
    }
  }

  async addToken(provider: Account["provider"], host: string, token: string) {
    const account = await api.accountAdd(provider, host, token);
    await this.load();
    return account;
  }

  async remove(id: string) {
    await api.accountRemove(id);
    await this.load();
  }

  async setDefault(id: string) {
    await api.accountSetDefault(id);
    await this.load();
  }

  forHost(host: string): Account | null {
    const h = host.toLowerCase();
    return this.list.find((a) => a.host === h && a.isDefault) ?? this.list.find((a) => a.host === h) ?? null;
  }

  openDialog() {
    this.dialogOpen = true;
  }

  closeDialog() {
    this.dialogOpen = false;
  }
}

export const accounts = new Accounts();

/** Two letters for an avatar circle (no network request for pictures). */
export function initials(a: Pick<Account, "login" | "name">): string {
  const src = (a.name || a.login).trim();
  const parts = src.split(/[\s._-]+/).filter(Boolean);
  const text = parts.length > 1 ? parts[0][0] + parts[1][0] : src.slice(0, 2);
  return text.toUpperCase();
}

/** Page where a personal access token can be created, with the right scopes preselected. */
export function tokenUrl(provider: Account["provider"], host: string): string {
  const h = host || "github.com";
  switch (provider) {
    case "github":
      return `https://${h}/settings/tokens/new?scopes=repo,read:org,workflow&description=Grafit`;
    case "gitlab":
      return `https://${h}/-/user_settings/personal_access_tokens?name=Grafit&scopes=api,read_user,write_repository`;
    case "gitea":
      return `https://${h}/user/settings/applications`;
    case "bitbucket":
      return `https://${h}/plugins/servlet/access-tokens/manage`;
    case "azure":
      return h === "dev.azure.com" ? "https://dev.azure.com/_usersSettings/tokens" : `https://${h}/_usersSettings/tokens`;
  }
}
