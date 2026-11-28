<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte";
</script>

<main class="placeholder">
  <h1>{i18n.t.app.name}</h1>
</main>

<style>
  .placeholder {
    flex: 1;
    display: grid;
    place-items: center;
    color: var(--text-faint);
  }

  h1 {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
    letter-spacing: -0.02em;
  }
</style>
