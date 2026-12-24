<script lang="ts">
  import { untrack } from "svelte";
  import { errorMessage, listImages, type Filters, type Game, type GridImage, type Slot } from "./api";
  import Icon from "./Icon.svelte";
  import Lightbox from "./Lightbox.svelte";
  import { isVideo } from "./media";
  import Media from "./Media.svelte";
  import Switch from "./Switch.svelte";

  interface Props {
    game: Game;
    filters: Filters;
    /** Image choisie pour chaque emplacement de ce jeu. */
    chosen: Partial<Record<Slot, GridImage>>;
    onchoose: (slot: Slot, image: GridImage | undefined) => void;
    onsettings: () => void;
  }
  let { game, filters = $bindable(), chosen, onchoose, onsettings }: Props = $props();

  const slots: { id: Slot; label: string; ratio: string; tile: string }[] = [
    { id: "portrait", label: "Grid", ratio: "2 / 3", tile: "130px" },
    { id: "landscape", label: "Grid horizontale", ratio: "460 / 215", tile: "220px" },
    { id: "hero", label: "Hero", ratio: "1920 / 620", tile: "300px" },
  ];

  let slot = $state(slots[0]);
  let zoomed = $state<number>();
  let images = $state.raw<GridImage[]>([]);
  let page = 0;
  let hasMore = $state(false);
  let loading = $state(false);
  let error = $state("");
  // Une réponse qui arrive après un changement de jeu ou de filtre est ignorée.
  let request = 0;

  async function load(appId: number, slotId: Slot, wanted: Filters, next = 0) {
    const current = ++request;
    const previous = next === 0 ? [] : images;
    if (next === 0) {
      images = [];
      hasMore = false;
    }
    loading = true;
    error = "";
    try {
      const result = await listImages(appId, slotId, wanted, next);
      if (current !== request) return;
      const known = new Set(previous.map((image) => image.id));
      images = [...previous, ...result.images.filter((image) => !known.has(image.id))];
      hasMore = result.has_more;
      page = next;
    } catch (e) {
      if (current === request) error = errorMessage(e);
    } finally {
      if (current === request) loading = false;
    }
  }

  const loadPage = (next: number) => load(game.app_id, slot.id, $state.snapshot(filters), next);

  /** Un second clic sur l'image choisie revient à l'image d'origine. */
  const choose = (image: GridImage) =>
    onchoose(slot.id, image.id === chosen[slot.id]?.id ? undefined : image);

  $effect(() => {
    const args = [game.app_id, slot.id, $state.snapshot(filters)] as const;
    untrack(() => load(...args));
  });
</script>

<div class="bar">
  <div class="tabs slots" role="group" aria-label="Type d'image">
    {#each slots as option (option.id)}
      <button aria-pressed={slot.id === option.id} onclick={() => (slot = option)}>{option.label}</button>
    {/each}
  </div>
  <Switch bind:checked={filters.nsfw_only} label="NSFW uniquement" />
  <Switch bind:checked={filters.animated} label="Images animées" />
</div>

<section class="results" style:--tile={slot.tile} aria-label="Images proposées" aria-busy={loading}>
  {#each images as image, index (image.id)}
    <div class="tile" style:aspect-ratio={slot.ratio}>
      <button
        class="pick"
        aria-pressed={image.id === chosen[slot.id]?.id}
        aria-label="Image {index + 1}{image.author?.name ? `, par ${image.author.name}` : ''}"
        title={image.author?.name ? `Par ${image.author.name}, ${image.width} × ${image.height}` : undefined}
        onclick={() => choose(image)}
        ondblclick={() => (zoomed = index)}
      >
        <Media src={image.thumb} />
      </button>
      {#if isVideo(image.thumb)}<span>Animée</span>{/if}
      <button class="zoom" aria-label="Agrandir l'image {index + 1}" title="Agrandir" onclick={() => (zoomed = index)}>
        <Icon name="zoom" />
      </button>
    </div>
  {/each}
  <div class="message">
    {#if error}
      <p role="alert">{error}</p>
      <div class="row">
        <button class="pill" onclick={() => loadPage(images.length ? page + 1 : 0)}>Réessayer</button>
        <button class="pill" onclick={onsettings}>Réglages</button>
      </div>
    {:else if loading}
      <p role="status">Chargement des images…</p>
    {:else if !images.length}
      <p role="status">Aucune image ne correspond à ces filtres pour ce jeu.</p>
    {:else if hasMore}
      <button class="pill" onclick={() => loadPage(page + 1)}>Afficher plus d'images</button>
    {/if}
  </div>
</section>

{#if zoomed !== undefined}
  <Lightbox
    {images}
    start={zoomed}
    chosenId={chosen[slot.id]?.id}
    onchoose={(image) => onchoose(slot.id, image)}
    onclose={() => (zoomed = undefined)}
  />
{/if}

<style>
  .slots {
    margin-right: auto;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 20px;
    padding: 0 32px 0 8px;
  }
  .results {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(var(--tile), 1fr));
    /* Chaque ligne garde la hauteur des images, même quand il y en a trop pour l'écran. */
    grid-auto-rows: max-content;
    align-content: start;
    gap: 18px;
    margin-top: 6px;
    padding: 8px 22px 28px 8px;
  }
  .tile {
    position: relative;
    min-width: 0;
    border-radius: 10px;
    background: #21252d;
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
  }
  .pick {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
  }
  .zoom {
    position: absolute;
    top: 8px;
    right: 8px;
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: rgb(10 12 16 / 0.8);
    opacity: 0;
  }
  .tile:hover .zoom,
  .zoom:focus-visible {
    opacity: 1;
  }
  .pick[aria-pressed="true"] {
    box-shadow: 0 0 0 3px var(--bg), 0 0 0 6px #fff;
  }
  .tile :global(:is(img, video)) {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: inherit;
  }
  .tile span {
    position: absolute;
    left: 8px;
    bottom: 8px;
    pointer-events: none;
    padding: 3px 9px;
    border-radius: 10px;
    background: rgb(10 12 16 / 0.8);
    font-size: 12px;
    font-weight: 600;
  }
  .message {
    grid-column: 1 / -1;
    display: grid;
    justify-items: start;
    gap: 12px;
  }
</style>
