<script lang="ts">
  let { checked, label, onchange }: { checked: boolean; label: string; onchange: (v: boolean) => void } = $props();
</script>

<button class="switch" class:on={checked} role="switch" aria-checked={checked} aria-label={label} onclick={() => onchange(!checked)}>
  <span></span>
</button>

<style>
  .switch {
    position: relative;
    width: 40px;
    height: 22px;
    flex: none;
    padding: 0;
    border: 0;
    border-radius: 999px;
    background: var(--line-strong);
    transition: background-color var(--dur-med) var(--ease-out);
  }

  .switch span {
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgb(0 0 0 / 0.3);
    transition: transform var(--dur-med) var(--ease-out);
  }

  .switch.on {
    background: var(--accent);
  }

  .switch.on span {
    transform: translateX(18px);
  }
</style>
