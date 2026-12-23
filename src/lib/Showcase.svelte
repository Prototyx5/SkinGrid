<script lang="ts">
  import { fade } from "svelte/transition";
  import type { Game, GridImage, Slot } from "./api";
  import Brand from "./Brand.svelte";
  import Cover from "./Cover.svelte";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import Library from "./Library.svelte";
  import Media from "./Media.svelte";
  import { readFlag, writeFlag } from "./preferences";
  import { normalize } from "./search";
  import { heroSources } from "./steam-images";
  import SteamImage from "./SteamImage.svelte";

  interface Props {
    games: Game[];
    loading: boolean;
    error: string;
    onrefresh: () => void;
    onsettings: () => void;
  }
  let { games, loading, error, onrefresh, onsettings }: Props = $props();

  let query = $state("");
  let picked = $state.raw<Game>();
  let wide = $state(readFlag("wide_library", true));
  let choices = $state.raw<Record<number, Partial<Record<Slot, GridImage>>>>({});

  const indexed = $derived(games.map((game) => ({ game, key: normalize(game.name) })));
  const visible = $derived.by(() => {
    const words = normalize(query).split(" ");
    return indexed.filter(({ key }) => words.every((word) => key.includes(word))).map(({ game }) => game);
  });
  const selected = $derived(picked ?? games[0]);
  const chosen = $derived(choices[selected?.app_id] ?? {});

  function resize(value: boolean) {
    wide = value;
    writeFlag("wide_library", value);
  }

  function choose(slot: Slot, image: GridImage | undefined) {
    choices = { ...choices, [selected.app_id]: { ...chosen, [slot]: image } };
  }
</script>

<div class={["showcase", { wide }]}>
  <div class="backdrop" aria-hidden="true">
    {#if selected}
      {#key chosen.hero?.url ?? selected.app_id}
        <div transition:fade={{ duration: 200 }}>
          {#if chosen.hero}
            <img src={chosen.hero.url} alt="" />
          {:else}
            <SteamImage sources={heroSources(selected.app_id)} />
          {/if}
        </div>
      {/key}
    {/if}
  </div>

  <header>
    <Brand />
    <label>
      <Icon name="search" />
      <input type="search" bind:value={query} placeholder="Rechercher un jeu" aria-label="Rechercher un jeu" />
    </label>
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="pill" onclick={onrefresh} disabled={loading}>{loading ? "Actualisation…" : "Actualiser"}</button>
      <button class="pill" onclick={onsettings}>Réglages</button>
    </div>
  </header>

  <Library
    title="Mes jeux"
    games={visible}
    {selected}
    {wide}
    onselect={(game) => (picked = game)}
    onresize={resize}
  >
    {#snippet empty()}
      <p>{games.length ? "Aucun jeu trouvé" : "Ce compte ne possède aucun jeu."}</p>
    {/snippet}
  </Library>

  {#if selected}
    <main>
      <div class="title">
        <div class="chosen">
          {#if chosen.portrait}
            {#key chosen.portrait.id}<Media src={chosen.portrait.url} alt="Grid choisie" />{/key}
          {:else}
            {#key selected.app_id}<Cover appId={selected.app_id} name={selected.name} />{/key}
          {/if}
        </div>
        <div class="text">
          <h1 title={selected.name}>{selected.name}</h1>
          <div class="row">
            <button class="pill primary" disabled title="Disponible dans la prochaine version">
              <Icon name="check" />Appliquer dans Steam
            </button>
            <button class="pill" disabled title="Disponible dans la prochaine version">
              <Icon name="download" />Télécharger
            </button>
          </div>
        </div>
      </div>
      <Gallery game={selected} {chosen} onchoose={choose} {onsettings} />
    </main>
  {/if}
</div>

<style>
  .showcase {
    --stage: 52vh;
    position: relative;
    height: 100vh;
    display: grid;
    grid-template: "header" 76px "strip" 130px "main" minmax(0, 1fr) / minmax(0, 1fr);
    overflow: hidden;
  }
  .showcase.wide {
    grid-template: "header header" 76px "library main" minmax(0, 1fr) / clamp(340px, 38.4vw, 552px) minmax(0, 1fr);
  }

  .backdrop {
    /* Garde les voiles sombres derrière le contenu. */
    isolation: isolate;
    position: absolute;
    inset: 0 0 auto;
    height: var(--stage);
    background: linear-gradient(120deg, #1d2430, #10131a);
  }
  .backdrop > div {
    position: absolute;
    inset: 0;
  }
  .backdrop :global(img) {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  /* Assombrit l'image pour que le texte reste lisible. */
  .backdrop::after {
    content: "";
    position: absolute;
    inset: 0 0 -1px;
    background:
      linear-gradient(180deg, rgb(10 12 16 / 0.45) 0, rgb(10 12 16 / 0) 28%, rgb(10 12 16 / 0.3) 58%, var(--bg) 100%),
      linear-gradient(90deg, rgb(10 12 16 / 0.72) 0, rgb(10 12 16 / 0) 58%);
  }
  .wide .backdrop::before {
    content: "";
    position: absolute;
    inset: 0;
    z-index: 1;
    background: linear-gradient(90deg, rgb(10 12 16 / 0.72) 0, rgb(10 12 16 / 0.7) 36%, rgb(10 12 16 / 0.4) 48%, rgb(10 12 16 / 0) 72%);
  }

  header,
  main,
  .showcase > :global(section) {
    position: relative;
  }
  header {
    grid-area: header;
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 0 32px;
  }
  header label {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: 0 1 360px;
    min-width: 160px;
    height: 44px;
    padding: 0 14px;
    border-radius: 22px;
    background: rgb(38 43 53 / 0.85);
  }
  header label:focus-within {
    outline: 2px solid #fff;
    outline-offset: 3px;
  }
  header input {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    outline: 0;
    background: none;
    font-size: 14px;
  }
  header p {
    font-size: 14px;
  }
  .actions {
    display: flex;
    gap: 10px;
    margin-left: auto;
  }

  main {
    grid-area: main;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding-left: 24px;
  }
  .title {
    flex: none;
    display: flex;
    align-items: flex-end;
    gap: 28px;
    min-height: calc(var(--stage) - 206px);
    padding: 12px 32px 24px 8px;
  }
  .wide .title {
    min-height: calc(var(--stage) - 76px);
  }
  .chosen {
    flex: none;
    width: clamp(84px, 15.5vh, 140px);
    aspect-ratio: 2 / 3;
    border-radius: 10px;
    overflow: hidden;
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  .chosen :global(:is(img, video)) {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .text {
    flex: 1;
    min-width: 0;
  }
  h1 {
    margin-bottom: 16px;
    font-size: clamp(28px, 3.9vw, 56px);
    line-height: 1.16;
    letter-spacing: -0.03em;
    text-shadow: 0 2px 20px rgb(10 12 16 / 0.55);
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    overflow: hidden;
    overflow-wrap: anywhere;
  }
</style>
