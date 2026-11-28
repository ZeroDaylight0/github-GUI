<script lang="ts">
  import "$lib/styles/base.css";
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { settings } from "$lib/stores/settings.svelte";
  import { i18n } from "$lib/i18n/index.svelte";

  let { children } = $props();

  // Keep the tray menu in the same language as the window.
  $effect(() => {
    const { show, quit } = i18n.t.tray;
    if ("__TAURI_INTERNALS__" in window) {
      invoke("set_tray_labels", { show, quit }).catch(() => {});
    }
  });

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
