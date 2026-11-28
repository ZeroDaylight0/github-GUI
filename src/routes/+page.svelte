<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Welcome from "$lib/components/Welcome.svelte";
  import ProjectView from "$lib/components/ProjectView.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { onFolderDrop } from "$lib/folders";

  let dragging = $state(false);

  onMount(() => {
    project.init();
    let unlisten = () => {};
    onFolderDrop((state, paths) => {
      dragging = state === "enter" || state === "over";
      if (state === "drop" && paths[0]) project.open(paths[0]);
    }).then((u) => (unlisten = u));
    return () => unlisten();
  });
</script>

<div class="page">
  {#key project.repo?.path ?? ""}
    <div class="screen" in:fade={{ duration: 160 }}>
      {#if project.repo}
        <ProjectView />
      {:else}
        <Welcome {dragging} />
      {/if}
    </div>
  {/key}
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
