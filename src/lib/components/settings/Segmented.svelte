<script lang="ts" generics="T extends string | number">
  let {
    value,
    options,
    label,
    onchange,
  }: { value: T; options: { value: T; label: string }[]; label: string; onchange: (v: T) => void } = $props();
</script>

<div class="seg" role="radiogroup" aria-label={label}>
  {#each options as o (o.value)}
    <button role="radio" aria-checked={value === o.value} class:on={value === o.value} onclick={() => onchange(o.value)}>
      {o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    display: flex;
    padding: 2px;
    background: var(--surface-2);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }

  button {
    padding: 6px 12px;
    border: 0;
    border-radius: calc(var(--radius-sm) - 2px);
    background: transparent;
    color: var(--text-muted);
    font-size: 0.95em;
    white-space: nowrap;
    transition:
      background-color var(--dur-med) var(--ease-out),
      color var(--dur-med);
  }

  button:hover {
    color: var(--text);
  }

  button.on {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }
</style>
