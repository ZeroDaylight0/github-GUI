<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Welcome from "$lib/components/Welcome.svelte";
  import ProjectView from "$lib/components/ProjectView.svelte";
  import Settings from "$lib/components/Settings.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { onFolderDrop } from "$lib/folders";

  let dragging = $state(false);

  function onKey(e: KeyboardEvent) {
    if (e.ctrlKey && e.key === ",") {
      e.preventDefault();
      ui.toggleSettings();
    } else if (e.key === "Escape" && ui.settingsOpen) {
      ui.closeSettings();
    }
  }

  onMount(() => {
    project.init();
    let unlisten = () => {};
    onFolderDrop((state, paths) => {
      dragging = state === "enter" || state === "over";
      if (state === "drop" && paths[0]) {
        ui.closeSettings();
        project.open(paths[0]);
      }
    }).then((u) => (unlisten = u));
    return () => unlisten();
  });
</script>

<svelte:window onkeydown={onKey} />

<div class="page">
  {#if ui.settingsOpen}
    <div class="screen">
      <Settings />
    </div>
  {:else}
    {#key project.repo?.path ?? ""}
      <div class="screen" in:fade={{ duration: 160 }}>
        {#if project.repo}
          <ProjectView />
        {:else}
          <Welcome {dragging} />
        {/if}
      </div>
    {/key}
  {/if}
  <StatusBar />
</div>

<style>
  .page {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .screen {
    flex: 1;
    min-height: 0;
    display: flex;
  }
</style>
