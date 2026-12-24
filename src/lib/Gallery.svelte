<script lang="ts">
  import { untrack } from "svelte";
  import type { Filters, Game, GridImage, Slot } from "./api";
  import Icon from "./Icon.svelte";
  import Lightbox from "./Lightbox.svelte";
  import { isVideo } from "./media";
  import Media from "./Media.svelte";
  import { SlotImages } from "./slot-images.svelte";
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

  // L'ordre est celui des onglets et celui dans lequel on cherche le premier qui a des images.
  // Le composant est recréé à chaque jeu ouvert : `game` ne change pas ici.
  const slots = (
    [
      { id: "portrait", label: "Grid", ratio: "2 / 3", tile: "130px" },
      { id: "landscape", label: "Grid horizontale", ratio: "460 / 215", tile: "220px" },
      { id: "hero", label: "Hero", ratio: "1920 / 620", tile: "300px" },
    ] as const
  ).map((slot) => ({ ...slot, list: new SlotImages(untrack(() => game.app_id), slot.id) }));

  let zoomed = $state<number>();
  /** Onglet demandé par la personne. Il cède la place s'il est vide. */
  let wanted = $state<(typeof slots)[number]>();
  const slot = $derived(
    wanted && !wanted.list.empty ? wanted : (slots.find(({ list }) => !list.empty) ?? slots[0]),
  );
  const list = $derived(slot.list);

  /** Un second clic sur l'image choisie revient à l'image d'origine. */
  const choose = (image: GridImage) =>
    onchoose(slot.id, image.id === chosen[slot.id]?.id ? undefined : image);

  $effect(() => {
    const current = $state.snapshot(filters);
    untrack(() => slots.forEach(({ list }) => list.restart(current)));
  });
</script>

<div class="bar">
  <div class="tabs slots" role="group" aria-label="Type d'image">
    {#each slots as option (option.id)}
      <button
        aria-pressed={slot.id === option.id}
        disabled={option.list.empty}
        title={option.list.empty ? "Aucune image avec ces filtres" : undefined}
        onclick={() => (wanted = option)}>{option.label}</button
      >
    {/each}
  </div>
  <Switch bind:checked={filters.nsfw_only} label="NSFW uniquement" />
  <Switch bind:checked={filters.animated} label="Images animées" />
</div>

<section class="results" style:--tile={slot.tile} aria-label="Images proposées" aria-busy={list.loading}>
  {#each list.images as image, index (image.id)}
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
    {#if list.error}
      <p role="alert">{list.error}</p>
      <div class="row">
        <button class="pill" onclick={() => list.more()}>Réessayer</button>
        <button class="pill" onclick={onsettings}>Réglages</button>
      </div>
    {:else if list.loading}
      <p role="status">Chargement des images…</p>
    {:else if list.empty}
      <p role="status">SteamGridDB n'a aucune image pour ce jeu avec ces filtres.</p>
    {:else if list.hasMore}
      <button class="pill" onclick={() => list.more()}>Afficher plus d'images</button>
    {/if}
  </div>
</section>

{#if zoomed !== undefined}
  <Lightbox
    images={list.images}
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
