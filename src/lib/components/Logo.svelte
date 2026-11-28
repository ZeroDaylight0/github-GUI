<script lang="ts">
  let { size = 20 }: { size?: number } = $props();
</script>

<!-- The Grafit mark: a "G" drawn as a git graph (same shape as the app icon). -->
<svg width={size} height={size} viewBox="0 0 1024 1024" aria-hidden="true">
  <defs>
    <linearGradient id="grafit-mark" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#9566ff" />
      <stop offset="0.55" stop-color="#6230e6" />
      <stop offset="1" stop-color="#e5394b" />
    </linearGradient>
  </defs>
  <rect x="32" y="32" width="960" height="960" rx="224" fill="url(#grafit-mark)" />
  <g fill="none" stroke="#fff" stroke-linecap="round" stroke-width="104">
    <path d="M 690.2 334 A 252 252 0 1 0 764 512" />
    <path d="M 764 512 L 556 512" />
  </g>
  <circle cx="690.2" cy="334" r="84" fill="#fff" />
  <circle cx="690.2" cy="334" r="36" fill="#6a35ee" />
  <circle cx="540" cy="512" r="78" fill="#fff" />
  <circle cx="540" cy="512" r="32" fill="#e5394b" />
</svg>
