<script lang="ts">
  import type { Game, Setup } from "./api";
  import Brand from "./Brand.svelte";
  import ConnectionForm from "./ConnectionForm.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    setup: Setup;
    onsaved: (games: Game[]) => void;
    onback: () => void;
  }
  let { setup, onsaved, onback }: Props = $props();
  const t = $derived(i18n.t.connection);
</script>

<main class="center">
  <div>
    <div class="top">
      <Brand />
      <button class="pill" onclick={onback}><Icon name="previous" />{i18n.t.tour.back}</button>
    </div>
    <h1>{t.title}</h1>
    <ConnectionForm {setup} submitLabel={t.show} submitIcon="next" {onsaved} />
  </div>
</main>

<style>
  .center > div {
    display: grid;
    gap: 1.1rem;
    width: min(30rem, calc(100vw - 4rem));
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  h1 {
    font-size: 28px;
    letter-spacing: -0.02em;
  }
</style>
