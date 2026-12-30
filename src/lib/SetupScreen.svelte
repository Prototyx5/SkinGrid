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

<!-- La même disposition que les réglages : la personne y retrouvera ces trois cartes. -->
<div class="page">
  <header>
    <Brand />
    <button class="pill" onclick={onback}><Icon name="previous" />{i18n.t.tour.back}</button>
  </header>
  <main>
    <h1>{t.title}</h1>
    <p>{t.intro}</p>
    <ConnectionForm {setup} {onsaved} />
  </main>
</div>

<style>
  .page {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    height: 76px;
    padding: 0 32px;
  }
  main {
    width: min(1600px, 100%);
    /* Un peu au-dessus du milieu, là où l'œil le cherche. */
    margin: auto;
    padding: 0 32px 76px;
  }
  h1 {
    font-size: 32px;
    letter-spacing: -0.02em;
  }
  p {
    margin: 6px 0 24px;
    color: var(--muted);
  }
</style>
