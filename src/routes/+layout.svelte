<script lang="ts">
  import "$lib/styles/base.css";
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import { settings } from "$lib/stores/settings.svelte";

  let { children } = $props();

  onMount(() => {
    settings.init();
    // The window starts hidden so it never flashes an unstyled frame.
    if ("__TAURI_INTERNALS__" in window) {
      requestAnimationFrame(() => getCurrentWindow().show());
    }
  });
</script>

<div class="app">
  <TitleBar />
  <div class="content">
    {@render children()}
  </div>
</div>

<style>
  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--bg);
  }

  .content {
    flex: 1;
    min-height: 0;
    display: flex;
  }
</style>
