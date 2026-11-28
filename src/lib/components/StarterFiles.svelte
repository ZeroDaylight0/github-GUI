<script lang="ts" module>
  export interface StarterChoice {
    readme: boolean;
    gitignore: string;
    license: string;
  }

  export const GITIGNORES = ["none", "node", "web", "python", "rust", "go", "java", "dotnet", "cpp", "unity"] as const;
  export const LICENSES = ["mit", "apache-2.0", "gpl-3.0", "bsd-3-clause", "mpl-2.0", "unlicense"] as const;

  export const emptyStarter = (): StarterChoice => ({ readme: false, gitignore: "", license: "" });
  export const hasStarter = (c: StarterChoice) => c.readme || !!c.gitignore || !!c.license;
</script>

<script lang="ts">
  import { i18n } from "$lib/i18n/index.svelte";

  let { value = $bindable() }: { value: StarterChoice } = $props();
  const t = $derived(i18n.t.hub);

  const gitignoreNames: Record<string, string> = {
    none: "",
    node: "Node.js",
    web: "Web (Vite, Next, Svelte)",
    python: "Python",
    rust: "Rust",
    go: "Go",
    java: "Java, Kotlin",
    dotnet: ".NET, C#",
    cpp: "C, C++",
    unity: "Unity",
  };
  const licenseNames: Record<string, string> = {
    mit: "MIT",
    "apache-2.0": "Apache 2.0",
    "gpl-3.0": "GPL 3.0",
    "bsd-3-clause": "BSD 3-Clause",
    "mpl-2.0": "Mozilla 2.0",
    unlicense: "Unlicense",
  };
</script>

<div class="starter">
  <label class="check-row"><input type="checkbox" bind:checked={value.readme} />README.md</label>
  <label class="pick">
    <span>.gitignore</span>
    <select class="input" bind:value={value.gitignore}>
      <option value="">{t.starterSkip}</option>
      {#each GITIGNORES as g (g)}<option value={g}>{g === "none" ? t.starterBasic : gitignoreNames[g]}</option>{/each}
    </select>
  </label>
  <label class="pick">
    <span>{t.starterLicense}</span>
    <select class="input" bind:value={value.license}>
      <option value="">{t.starterSkip}</option>
      {#each LICENSES as l (l)}<option value={l}>{licenseNames[l]}</option>{/each}
    </select>
  </label>
</div>

<style>
  .starter {
    display: grid;
    grid-template-columns: 1fr 1fr;
    align-items: end;
    gap: 8px 10px;
  }

  .pick {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .pick select {
    width: 100%;
    min-width: 0;
  }

  .check-row {
    grid-column: 1 / -1;
    height: 24px;
  }

  @media (max-width: 520px) {
    .starter {
      grid-template-columns: 1fr;
    }
  }
</style>
