<script lang="ts">
  import Brand from "./Brand.svelte";
  import { languages, type Language } from "./i18n/index.svelte";

  let { onchoose }: { onchoose: (language: Language) => void } = $props();
</script>

<!-- La langue n'est pas encore connue : la question est posée dans les deux. -->
<main class="center">
  <Brand />
  <h1>Choose your language</h1>
  <p lang="fr">Choisissez votre langue</p>
  <div class="row">
    {#each languages as { id, name } (id)}
      <button class={["pill", { primary: id === "en" }]} lang={id} onclick={() => onchoose(id)}>{name}</button>
    {/each}
  </div>
</main>

<style>
  main {
    text-align: center;
  }
  h1 {
    font-size: 28px;
    letter-spacing: -0.02em;
  }
  p {
    margin-bottom: 0.6rem;
    color: var(--muted);
  }
</style>
