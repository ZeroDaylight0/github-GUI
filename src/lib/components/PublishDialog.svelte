<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { api } from "$lib/api";
  import { i18n } from "$lib/i18n/index.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { accounts } from "$lib/stores/accounts.svelte";
  import { toasts } from "$lib/stores/toasts.svelte";
  import { openExternal } from "$lib/folders";
  import Icon from "./Icon.svelte";
  import StarterFiles, { emptyStarter, hasStarter } from "./StarterFiles.svelte";

  let { onclose }: { onclose: () => void } = $props();
  const t = $derived(i18n.t.hub);

  let accountId = $state(accounts.current?.id ?? "");
  let name = $state(project.repo?.name.replace(/\s+/g, "-") ?? "");
  let description = $state("");
  let isPrivate = $state(true);
  let org = $state("");
  let busy = $state(false);
  let starter = $state(emptyStarter());
  let error = $state<string | null>(null);

  // Adding a remote by URL works without any account.
  let remoteUrl = $state("");

  $effect(() => {
    if (!accountId && accounts.current) accountId = accounts.current.id;
  });

  async function publish(e: Event) {
    e.preventDefault();
    busy = true;
    error = null;
    try {
      if (hasStarter(starter)) {
        // Written and committed first, so they are in the very first push.
        const path = project.repo!.path;
        const res = await api.repoStarterFiles(path, {
          readme: starter.readme ? name.trim() : undefined,
          description: description.trim() || undefined,
          gitignore: starter.gitignore || undefined,
          license: starter.license || undefined,
          author: accounts.list.find((a) => a.id === accountId)?.login,
        });
        if (res.written.length) await api.repoCommit(path, [{ message: t.starterCommit, files: res.written }]);
      }
      const url = await api.hostingPublish(project.repo!.path, accountId, {
        name: name.trim(),
        description: description.trim() || undefined,
        private: isPrivate,
        org: org.trim() || undefined,
      });
      await project.reopen();
      toasts.ok(t.published, url, { label: t.openPage, run: () => openExternal(url) });
      onclose();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }

  async function addRemote() {
    busy = true;
    error = null;
    try {
      await api.remoteAdd(project.repo!.path, "origin", remoteUrl.trim());
      await project.reopen();
      toasts.ok(t.remoteAdded);
      onclose();
    } catch (err) {
      error = String(err);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" transition:fade={{ duration: 140 }} onpointerdown={(e) => e.target === e.currentTarget && onclose()} role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="pub-title" transition:scale={{ start: 0.97, duration: 160 }}>
    <h2 id="pub-title">{t.publishRepo}</h2>
    <p class="muted">{t.publishIntro}</p>

    {#if accounts.list.length}
      <form class="form" onsubmit={publish}>
        <label class="field">
          {t.account}
          <select bind:value={accountId}>
            {#each accounts.list as a (a.id)}<option value={a.id}>{a.login} · {a.host}</option>{/each}
          </select>
        </label>
        <label class="field">{t.repoName}<input class="mono" bind:value={name} required /></label>
        <label class="field">{t.description}<input bind:value={description} /></label>
        <label class="field">{t.organization}<input bind:value={org} placeholder={t.organizationHint} /></label>
        <label class="check-row"><input type="checkbox" bind:checked={isPrivate} /><Icon name="lock" size={13} />{t.privateRepo}</label>
        <div class="starter-box">
          <div class="starter-title">{t.starterFiles}</div>
          <StarterFiles bind:value={starter} />
        </div>
        <div class="dialog-actions">
          <button type="button" class="btn" onclick={onclose}>{i18n.t.common.cancel}</button>
          <button class="btn primary" disabled={busy || !name.trim() || !accountId}>{#if busy}<span class="spinner"></span>{/if}{t.publish}</button>
        </div>
      </form>
    {:else}
      <button class="btn primary" onclick={() => accounts.openDialog()}><Icon name="user" size={14} />{t.addAccount}</button>
    {/if}

    <div class="or">{t.orAddRemote}</div>
    <div class="remote">
      <input class="input mono" placeholder="https://github.com/owner/repo.git" bind:value={remoteUrl} aria-label={t.remoteUrl} />
      <button class="btn" disabled={busy || !remoteUrl.trim()} onclick={addRemote}>{t.addRemote}</button>
    </div>

    {#if error}<div class="error-box">{error}</div>{/if}
  </div>
</div>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .starter-box {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
  }

  .starter-title {
    font-size: 12px;
    font-weight: 600;
    color: var(--text-muted);
  }

  .or {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--text-faint);
  }

  .remote {
    display: flex;
    gap: 8px;
  }
</style>
