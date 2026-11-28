<script lang="ts">
  let {
    value,
    min,
    max,
    step = 1,
    label,
    format = (v: number) => String(v),
    onchange,
  }: {
    value: number;
    min: number;
    max: number;
    step?: number;
    label: string;
    format?: (v: number) => string;
    onchange: (v: number) => void;
  } = $props();

  const pct = $derived(((value - min) / (max - min)) * 100);
</script>

<div class="slider">
  <input
    type="range"
    {min}
    {max}
    {step}
    {value}
    aria-label={label}
    style:--pct="{pct}%"
    oninput={(e) => onchange(Number((e.currentTarget as HTMLInputElement).value))}
  />
  <span class="mono value">{format(value)}</span>
</div>

<style>
  .slider {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 280px;
  }

  input {
    flex: 1;
    height: 4px;
    appearance: none;
    border-radius: 4px;
    background: linear-gradient(to right, var(--accent) var(--pct), var(--line-strong) var(--pct));
    outline-offset: 6px;
  }

  input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    border: 2px solid var(--accent);
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.35);
    cursor: pointer;
    transition: transform var(--dur-fast) var(--ease-out);
  }

  input::-webkit-slider-thumb:hover {
    transform: scale(1.15);
  }

  .value {
    width: 52px;
    text-align: right;
    font-size: 0.9em;
    color: var(--text-muted);
  }
</style>
