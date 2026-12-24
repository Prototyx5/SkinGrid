<script lang="ts">
  import type { Game, Setup } from "./api";
  import Brand from "./Brand.svelte";
  import ConnectionForm from "./ConnectionForm.svelte";
  import { i18n } from "./i18n/index.svelte";

  let { setup, onsaved }: { setup: Setup; onsaved: (games: Game[]) => void } = $props();
  const t = $derived(i18n.t.connection);
</script>

<main class="center">
  <div>
    <Brand />
    <h1>{t.title}</h1>
    <ConnectionForm {setup} submitLabel={t.show} {onsaved} />
  </div>
</main>

<style>
  .center > div {
    display: grid;
    gap: 1.1rem;
    width: min(30rem, calc(100vw - 4rem));
  }
  h1 {
    font-size: 28px;
    letter-spacing: -0.02em;
  }
</style>
