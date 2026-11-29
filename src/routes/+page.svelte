<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import Welcome from "$lib/components/Welcome.svelte";
  import ProjectView from "$lib/components/ProjectView.svelte";
  import Settings from "$lib/components/Settings.svelte";
  import StatusBar from "$lib/components/StatusBar.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import { shortcuts } from "$lib/stores/shortcuts.svelte";
  import { onFolderDrop, pickFolder } from "$lib/folders";
  import SafetyDialog from "$lib/components/stage/SafetyDialog.svelte";
  import ToolView from "$lib/components/ToolView.svelte";
  import { api, type ToolRequest } from "$lib/api";

  // Started by `git difftool` or `git mergetool`: only that comparison is shown.
  let tool = $state<ToolRequest | null | undefined>(undefined);
  api.toolRequest().then(
    (r) => ((tool = r), (ui.toolMode = !!r)),
    () => (tool = null),
  );

  let dragging = $state(false);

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
    const off = shortcuts.on("openFolder", async () => {
      const path = await pickFolder();
      if (path) {
        ui.closeSettings();
        await project.open(path);
      }
    });
    return () => {
      unlisten();
      off();
    };
  });
</script>

<div class="page">
  {#if tool}
    <div class="screen"><ToolView request={tool} /></div>
  {:else if tool === undefined}
    <div class="screen"></div>
  {:else if ui.settingsOpen}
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
  <SafetyDialog />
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
