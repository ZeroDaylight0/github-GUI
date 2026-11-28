<script lang="ts">
  let { size = 20 }: { size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
  <path d="M6 3v12" stroke="var(--accent)" stroke-width="2.4" stroke-linecap="round" fill="none" />
  <path d="M6 15c0-5 12-3 12-9" stroke="var(--accent-text)" stroke-width="2.4" stroke-linecap="round" fill="none" />
  <circle cx="6" cy="19" r="2.6" fill="var(--danger)" />
  <circle cx="18" cy="5" r="2.6" fill="var(--accent)" />
</svg>
