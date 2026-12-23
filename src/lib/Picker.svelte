<script lang="ts">
  import { onMount } from "svelte";
  import { errorMessage, listImages, type Filters, type Game, type GridImage, type Slot } from "./api";
  import { isVideo } from "./media";
  import Media from "./Media.svelte";

  interface Props {
    game: Game;
    onclose: () => void;
    onsettings: () => void;
  }
  let { game, onclose, onsettings }: Props = $props();

  const slots: { id: Slot; label: string; ratio: string; tile: string }[] = [
    { id: "portrait", label: "Grid verticale", ratio: "2 / 3", tile: "140px" },
    { id: "landscape", label: "Grid horizontale", ratio: "460 / 215", tile: "230px" },
    { id: "hero", label: "Hero", ratio: "1920 / 620", tile: "300px" },
  ];

  const FILTERS_KEY = "filters";
  function savedFilters(): Filters {
    try {
      const saved = JSON.parse(localStorage.getItem(FILTERS_KEY) ?? "{}");
      return { nsfw_only: saved.nsfw_only === true, animated: saved.animated !== false };
    } catch {
      return { nsfw_only: false, animated: true };
    }
  }

  let dialog: HTMLDialogElement;
  let slot = $state(slots[0]);
  let filters = $state(savedFilters());
  let images = $state.raw<GridImage[]>([]);
  let chosen = $state.raw<GridImage>();
  let page = 0;
  let hasMore = $state(false);
  let loading = $state(false);
  let error = $state("");
  // Une réponse qui arrive après un changement de filtre est ignorée.
  let request = 0;

  async function load(next = 0) {
    const current = ++request;
    if (next === 0) {
      images = [];
      chosen = undefined;
      hasMore = false;
    }
    loading = true;
    error = "";
    try {
      const result = await listImages(game.app_id, slot.id, $state.snapshot(filters), next);
      if (current !== request) return;
      const known = new Set(images.map((image) => image.id));
      images = [...images, ...result.images.filter((image) => !known.has(image.id))];
      hasMore = result.has_more;
      page = next;
    } catch (e) {
      if (current === request) error = errorMessage(e);
    } finally {
      if (current === request) loading = false;
    }
  }

  function changeFilters() {
    localStorage.setItem(FILTERS_KEY, JSON.stringify(filters));
    load();
  }

  onMount(() => {
    dialog.showModal();
    load();
  });
</script>

<dialog bind:this={dialog} {onclose} aria-labelledby="picker-title">
  <header>
    <button onclick={() => dialog.close()}>Retour</button>
    <h1 id="picker-title">{game.name}</h1>
    <button onclick={onsettings}>Réglages</button>
  </header>

  <div class="filters">
    <div class="row" role="group" aria-label="Type d'image">
      {#each slots as option (option.id)}
        <button
          aria-pressed={slot.id === option.id}
          onclick={() => {
            slot = option;
            load();
          }}>{option.label}</button
        >
      {/each}
    </div>
    <label class="switch">
      <input type="checkbox" role="switch" bind:checked={filters.nsfw_only} onchange={changeFilters} />
      NSFW uniquement
    </label>
    <label class="switch">
      <input type="checkbox" role="switch" bind:checked={filters.animated} onchange={changeFilters} />
      Images animées
    </label>
  </div>

  <div class="picker">
    <section class="results" style:--tile={slot.tile} aria-label="Images proposées" aria-busy={loading}>
      {#each images as image, index (image.id)}
        <button
          class="tile"
          style:aspect-ratio={slot.ratio}
          aria-pressed={chosen?.id === image.id}
          aria-label="Image {index + 1}{image.author ? `, par ${image.author.name}` : ''}"
          onclick={() => (chosen = image)}
        >
          <Media src={image.thumb} />
          {#if isVideo(image.thumb)}<span>Animée</span>{/if}
        </button>
      {/each}
      {#if error}
        <p role="alert">{error}</p>
        <div class="row"><button onclick={() => load(images.length ? page + 1 : 0)}>Réessayer</button></div>
      {:else if loading}
        <p role="status">Chargement des images…</p>
      {:else if !images.length}
        <p role="status">Aucune image ne correspond à ces filtres pour ce jeu.</p>
      {:else if hasMore}
        <div class="row"><button onclick={() => load(page + 1)}>Afficher plus d'images</button></div>
      {/if}
    </section>

    <aside class="preview" aria-label="Aperçu">
      {#if chosen}
        {#key chosen.id}<Media src={chosen.url} alt="Aperçu de l'image choisie" />{/key}
        <p>
          {chosen.width} × {chosen.height}{#if chosen.author}, par {chosen.author.name}{/if}
        </p>
      {:else}
        <p>Choisissez une image pour la voir en grand.</p>
      {/if}
    </aside>
  </div>
</dialog>
