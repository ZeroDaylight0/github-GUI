<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte";
  import { accounts, initials } from "$lib/stores/accounts.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { tip } from "$lib/tooltip";
  import Icon from "./Icon.svelte";

  let { compact = false }: { compact?: boolean } = $props();
  const t = $derived(i18n.t.hub);

  let confirm = $state<string | null>(null);

  const providerName = { github: "GitHub", gitlab: "GitLab", gitea: "Gitea", bitbucket: "Bitbucket", azure: "Azure DevOps" } as const;

  async function remove(id: string) {
    if (confirm !== id) {
      confirm = id;
      return;
    }
    confirm = null;
    try {
      await accounts.remove(id);
    } catch (e) {
      toasts.error(t.removeFailed, e);
    }
  }
</script>

<div class="list" class:compact>
  {#each accounts.list as a (a.id)}
    <div class="acc">
      <span class="avatar" data-provider={a.provider}>{initials(a)}</span>
      <span class="who">
        <span class="login">{a.name ?? a.login}</span>
        <span class="meta">{a.login} · {a.host === "github.com" ? providerName[a.provider] : a.host}</span>
      </span>
      {#if a.isDefault}
        <span class="chip accent" use:tip={t.defaultHint}>{t.default}</span>
      {:else}
        <button class="btn small" use:tip={t.makeDefaultHint} onclick={() => accounts.setDefault(a.id)}>{t.makeDefault}</button>
      {/if}
      <button class="btn small icon" class:danger={confirm === a.id} aria-label={t.signOut} use:tip={confirm === a.id ? t.confirmSignOut : t.signOut} onclick={() => remove(a.id)}>
        <Icon name={confirm === a.id ? "check" : "trash"} size={13} />
      </button>
    </div>
  {:else}
    <div class="empty">{t.noAccounts}</div>
  {/each}
  <button class="add" onclick={() => accounts.openDialog()}>
    <Icon name="plus" size={14} />{t.addAccount}
  </button>
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .acc {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    border: 1px solid var(--line);
  }

  .avatar {
    width: 32px;
    height: 32px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    font-size: 12px;
    font-weight: 700;
    background: var(--accent);
    color: var(--on-accent);
  }

  .avatar[data-provider="gitlab"] {
    background: #e24329;
    color: #fff;
  }

  .avatar[data-provider="bitbucket"] {
    background: #0052cc;
    color: #fff;
  }

  .avatar[data-provider="azure"] {
    background: #0078d4;
    color: #fff;
  }

  .avatar[data-provider="gitea"] {
    background: #609926;
    color: #fff;
  }

  .who {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .login {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .meta {
    font-size: 11.5px;
    color: var(--text-faint);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .empty {
    padding: 10px 2px;
    color: var(--text-faint);
  }

  .add {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    height: 36px;
    border: 1px dashed var(--accent-soft-line);
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--accent-text);
    font-weight: 600;
    transition: background-color var(--dur-fast);
  }

  .add:hover {
    background: var(--accent-soft);
  }

  .compact .acc {
    padding: 6px;
  }
</style>
