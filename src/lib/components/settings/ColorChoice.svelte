<script lang="ts">
  let {
    value,
    presets,
    themeLabel,
    customLabel,
    label,
    onchange,
  }: {
    value: string | null;
    presets: string[];
    themeLabel: string;
    customLabel: string;
    label: string;
    onchange: (v: string | null) => void;
  } = $props();

  const isCustom = $derived(value !== null && !presets.includes(value));
</script>

<div class="colors" role="radiogroup" aria-label={label}>
  <button class="swatch theme" class:on={value === null} role="radio" aria-checked={value === null} title={themeLabel} aria-label={themeLabel} onclick={() => onchange(null)}>
    <span>A</span>
  </button>
  {#each presets as color (color)}
    <button
      class="swatch"
      class:on={value === color}
      role="radio"
      aria-checked={value === color}
      aria-label={color}
      title={color}
      style:background={color}
      onclick={() => onchange(color)}
    ></button>
  {/each}
  <label class="swatch picker" class:on={isCustom} title={customLabel} style:background={isCustom ? value : undefined}>
    <span class="sr-only">{customLabel}</span>
    <input type="color" value={value ?? "#7b4cf5"} oninput={(e) => onchange((e.currentTarget as HTMLInputElement).value)} />
    {#if !isCustom}<span class="plus">+</span>{/if}
  </label>
</div>

<style>
  .colors {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }

  .swatch {
    position: relative;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 2px solid transparent;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(127 127 127 / 0.3);
    cursor: pointer;
    transition:
      transform var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast);
  }

  .swatch:hover {
    transform: scale(1.1);
  }

  .swatch.on {
    border-color: var(--text);
    box-shadow:
      inset 0 0 0 2px var(--bg),
      0 0 0 1px var(--line-strong);
  }

  .theme {
    display: grid;
    place-items: center;
    background: var(--surface-2);
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 700;
  }

  .picker {
    display: grid;
    place-items: center;
    background: conic-gradient(#e5394b, #e59c2f, #2fb67c, #2491d6, #7b4cf5, #c13cc9, #e5394b);
    overflow: hidden;
  }

  .picker input {
    position: absolute;
    inset: 0;
    opacity: 0;
    cursor: pointer;
  }

  .plus {
    color: #fff;
    font-weight: 700;
    text-shadow: 0 1px 2px rgb(0 0 0 / 0.5);
    pointer-events: none;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
