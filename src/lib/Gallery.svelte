<script lang="ts">
  import { onDestroy, tick, untrack } from "svelte";
  import {
    errorMessage,
    hasStyle,
    importImage,
    isImported,
    SLOTS,
    STYLES,
    type Author,
    type Filters,
    type Game,
    type GridImage,
    type Slot,
  } from "./api";
  import ActiveFilters from "./ActiveFilters.svelte";
  import Avatar from "./Avatar.svelte";
  import type { Source } from "./crop";
  import { dragScroll } from "./drag";
  import EmptyState from "./EmptyState.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import ImageFilters from "./ImageFilters.svelte";
  import ImportDialog from "./ImportDialog.svelte";
  import Lightbox from "./Lightbox.svelte";
  import { BLUR, isBlurred, isVideo } from "./media";
  import Media from "./Media.svelte";
  import { readChoice, readChoices, readFlag, writeChoice, writeChoices, writeFlag } from "./preferences";
  import { SlotImages, SORTS } from "./slot-images.svelte";
  import Swap from "./Swap.svelte";

  interface Props {
    game: Game;
    /** Onglet à ouvrir d'abord. */
    start?: Slot;
    filters: Filters;
    /** Image choisie pour chaque emplacement de ce jeu. */
    chosen: Partial<Record<Slot, GridImage>>;
    /** Adresse de l'image personnalisée que Steam utilise déjà. */
    current: (slot: Slot) => string | undefined;
    /** Numéro de l'image que l'app vient de poser dans Steam. */
    applied: (slot: Slot) => number | undefined;
    removing: boolean;
    /** Retire de Steam l'image personnalisée de cet emplacement. */
    onremove: (slot: Slot) => void;
    onchoose: (slot: Slot, image: GridImage | undefined) => void;
    onsettings: () => void;
  }
  let { game, start, filters = $bindable(), chosen, current, applied, removing, onremove, onchoose, onsettings }: Props = $props();

  const t = $derived(i18n.t.images);
  const shapes = {
    portrait: { ratio: "2 / 3", small: "130px", large: "190px" },
    landscape: { ratio: "460 / 215", small: "220px", large: "340px" },
    hero: { ratio: "1920 / 620", small: "300px", large: "460px" },
    logo: { ratio: "2 / 1", small: "220px", large: "340px" },
    // Assez grand pour la marque « Dans Steam » et les deux boutons.
    icon: { ratio: "1 / 1", small: "130px", large: "190px" },
  };
  // L'ordre des onglets est aussi celui dans lequel on cherche le premier qui a des images.
  // Le composant est recréé à chaque jeu ouvert : `game` ne change pas ici.
  const slots = SLOTS.map((id) => ({
    id,
    ...shapes[id],
    list: new SlotImages(untrack(() => game.app_id), id),
  }));

  let large = $state(readFlag("large_images", false));
  function resize(value: boolean) {
    large = value;
    writeFlag("large_images", value);
  }

  let styles = $state(readChoices("styles", STYLES));
  let sort = $state(readChoice("sort", SORTS));
  $effect(() => {
    writeChoices("styles", styles);
    writeChoice("sort", sort);
  });

  let zoomed = $state<number>();
  /** Seul auteur montré, dans tous les onglets. */
  let author = $state.raw<Author>();
  /** Onglet demandé par la personne. Il cède la place s'il est vide. */
  let wanted = $state(untrack(() => slots.find(({ id }) => id === start)));
  /** Steam n'a pas d'icône pour ce jeu : aucune ne pourrait prendre sa place. */
  const isMissing = (id: Slot) => id === "icon" && !game.icon;
  /** Une image choisie ou déjà dans Steam compte, même si SteamGridDB n'a rien. */
  const isEmpty = ({ id, list }: (typeof slots)[number]) =>
    isMissing(id) || (list.empty && (!!author || (!chosen[id] && !current(id))));
  const slot = $derived(
    wanted && !isEmpty(wanted) ? wanted : (slots.find((option) => !isEmpty(option)) ?? slots[0]),
  );
  const list = $derived(slot.list);
  const inSteam = $derived(author ? undefined : current(slot.id));
  /** Image floutée que la personne a demandé à voir. */
  let revealed = $state<string>();
  const isRevealed = $derived(!!inSteam && revealed === inSteam);
  /** Image de Steam reconnue dans la liste : elle n'est alors pas montrée une deuxième fois à part. */
  const listed = $derived(list.images.find((image) => image.id === applied(slot.id))?.id);

  /** Image de l'ordinateur choisie pour cet emplacement. */
  const imported = $derived(!author && isImported(chosen[slot.id]) ? chosen[slot.id] : undefined);

  let importing = $state(false);
  let importError = $state("");
  /** Image à placer et à rogner. `from` est l'emplacement qu'elle occupe déjà. */
  let placing = $state.raw<{ source: Source; from?: Slot }>();
  let left = false;
  onDestroy(() => (left = true));

  async function pickImage() {
    importing = true;
    importError = "";
    try {
      const source = await importImage();
      // Si un autre jeu a été ouvert entre-temps, l'image ne doit pas lui revenir.
      if (source && !left) placing = { source };
    } catch (e) {
      importError = errorMessage(e);
    } finally {
      importing = false;
    }
  }

  function use(image: GridImage, id: Slot) {
    if (placing?.from && placing.from !== id) onchoose(placing.from, undefined);
    onchoose(id, image);
    wanted = slots.find((option) => option.id === id);
  }

  /** Un second clic sur l'image choisie, ou un clic sur celle de Steam, annule le choix. */
  const choose = (image: GridImage) =>
    onchoose(slot.id, image.id === chosen[slot.id]?.id || image.id === applied(slot.id) ? undefined : image);

  $effect(() => {
    const current = $state.snapshot(filters);
    const wantedStyles = $state.snapshot(styles);
    untrack(() =>
      slots
        .filter(({ id }) => !isMissing(id))
        .forEach(({ id, list }) => list.show(current, wantedStyles.filter((style) => hasStyle(id, style)))),
    );
  });

  // Seul l'onglet ouvert est trié : un tri demande toutes les pages de la liste.
  $effect(() => list.sortBy(sort));

  let results: HTMLElement;
  $effect(() => {
    void sort;
    results.scrollTop = 0;
  });

  /** Image déjà dans Steam ou venue de l'ordinateur, montrée avant celles de SteamGridDB. */
  const apart = $derived(!!imported || (!!inSteam && listed === undefined));
  const filtering = $derived(!!author || filters.nsfw_only || !filters.animated || styles.length > 0);
  /** Retire tout ce qui cache des images. Le NSFW n'est jamais montré sans que la personne l'ait demandé. */
  function showAll() {
    filters = { nsfw_only: false, animated: true };
    styles = [];
    if (author) showAuthor(undefined);
  }

  /** Onglets qui peuvent avoir des images de l'auteur. */
  const searched = $derived(slots.filter(({ id }) => !isMissing(id)));
  const failed = $derived(searched.filter(({ list }) => list.error));
  /** Endroit de la liste où la personne a demandé un auteur : elle y revient ensuite. */
  let place: { slot: Slot; top: number } | undefined;

  async function showAuthor(value: Author | undefined) {
    if (value && !author) place = { slot: slot.id, top: results.scrollTop };
    author = value;
    searched.forEach(({ list }) => list.by(value));
    await tick();
    results.scrollTop = !value && place?.slot === slot.id ? place.top : 0;
  }
</script>

{#snippet remove()}
  <button
    class="corner"
    disabled={removing}
    aria-label={t.remove(i18n.t.slots[slot.id])}
    title={t.remove(i18n.t.slots[slot.id])}
    onclick={() => onremove(slot.id)}><Icon name={removing ? "spinner" : "trash"} /></button
  >
{/snippet}

<div class="bar-box">
  <div class="bar">
    <div class="tabs slots" role="group" aria-label={t.types} data-tour="slots">
      {#each slots as option (option.id)}
        <button
          aria-pressed={slot.id === option.id}
          disabled={isEmpty(option)}
          title={isMissing(option.id) ? t.noIcon : isEmpty(option) ? t.none : i18n.t.slotHelp[option.id]}
          onclick={() => (wanted = option)}
          >{i18n.t.slots[option.id]}{#if author && option.list.count}<span
              class={["count", { chosen: chosen[option.id] }]}>{option.list.count}</span
            >{/if}{#if chosen[option.id]}<i class={["dot", { counted: author && option.list.count }]} title={t.chosen}
              ><span class="hidden-text">{t.chosen}</span></i
            >{/if}</button
        >
      {/each}
    </div>
    <button class="pill import-button" disabled={importing} aria-busy={importing} title={t.importHelp} data-tour="import" onclick={pickImage}>
      <Icon name={importing ? "spinner" : "import"} /><span class="optional">{t.import}</span>
    </button>
    <div class="view" data-tour="filters">
      <div class="filters"><ImageFilters bind:filters bind:styles bind:sort slot={slot.id} /></div>
      <div class="tabs sizes" role="group" aria-label={t.size}>
        <button aria-pressed={!large} aria-label={t.small} title={t.small} onclick={() => resize(false)}>
          <Icon name="small" />
        </button>
        <button aria-pressed={large} aria-label={t.large} title={t.large} onclick={() => resize(true)}>
          <Icon name="large" />
        </button>
      </div>
    </div>
  </div>
</div>

<ActiveFilters
  bind:filters
  bind:styles
  slot={slot.id}
  {author}
  count={searched.reduce((total, { list }) => total + list.count, 0)}
  searching={searched.some(({ list }) => list.loading)}
  onretry={failed.length ? () => failed.forEach(({ list }) => list.more()) : undefined}
  onallauthors={() => showAuthor(undefined)}
/>
{#if importError}<p class="import" role="alert">{importError}</p>{/if}

<section
  class={["results", slot.id, { none: list.empty && !apart, alone: list.empty && apart }]}
  bind:this={results}
  {@attach dragScroll("y")}
  style:--tile={large ? slot.large : slot.small}
  aria-label={t.list}
  aria-busy={list.loading}
  data-tour="results"
>
  {#if imported}
    <div class="tile" style:aspect-ratio={slot.ratio}>
      <button class="pick" aria-pressed="true" title={t.unchoose} aria-label={t.unchoose} onclick={() => onchoose(slot.id, undefined)}>
        <Media src={imported.thumb} />
      </button>
      <span class="badge pending">{t.chosen}</span>
      {#if imported.source}
        <button
          class="corner"
          aria-label={i18n.t.import.edit}
          title={i18n.t.import.edit}
          onclick={() => (placing = { source: imported.source!.from, from: slot.id })}><Icon name="edit" /></button
        >
      {/if}
    </div>
  {/if}
  {#if inSteam && listed === undefined}
    <div class="tile" style:aspect-ratio={slot.ratio}>
      <button
        class="pick"
        aria-pressed={!chosen[slot.id]}
        aria-label={t.keepCurrent}
        title={t.keepCurrent}
        onclick={() => onchoose(slot.id, undefined)}
      >
        <Media src={isRevealed ? inSteam.replace(BLUR, "") : inSteam} />
      </button>
      <span class="badge steam"><Icon name="check" />{t.current}</span>
      {#if isBlurred(inSteam)}
        <button
          class="corner beside"
          aria-label={isRevealed ? t.blur : t.reveal}
          title={isRevealed ? t.blur : t.reveal}
          onclick={() => (revealed = isRevealed ? undefined : inSteam)}
          ><Icon name={isRevealed ? "hide" : "show"} /></button
        >
      {/if}
      {@render remove()}
    </div>
  {/if}
  {#each list.images as image, index (image.id)}
    <div class="item">
      <div class="tile" style:aspect-ratio={slot.ratio}>
        <button
          class="pick"
          aria-pressed={image.id === (chosen[slot.id]?.id ?? listed)}
          aria-label={t.image(index + 1, image.author?.name)}
          title={image.author?.name ? t.by(image.author.name, `${image.width} × ${image.height}`) : undefined}
          onclick={() => choose(image)}
          ondblclick={() => (zoomed = index)}
        >
          <Media src={image.thumb} />
        </button>
        {#if image.id === chosen[slot.id]?.id || image.id === listed}
          {const waiting = $derived(image.id === chosen[slot.id]?.id)}
          <!-- Une seule marque pour les deux états : elle change sous les yeux quand l'image est appliquée. -->
          <span class={["badge", waiting ? "pending" : "steam"]}>
            <Swap id={String(waiting)}>{#if !waiting}<Icon name="check" />{/if}{waiting ? t.chosen : t.current}</Swap>
          </span>
        {:else if isVideo(image.thumb)}
          <span class="badge">{t.isAnimated}</span>
        {/if}
        {#if image.id === listed}{@render remove()}{/if}
        <button class={["corner zoom", { beside: image.id === listed }]} aria-label={t.enlargeImage(index + 1)} title={t.enlarge} onclick={() => (zoomed = index)}>
          <Icon name="zoom" />
        </button>
      </div>
      {#if image.author?.name && !author}
        <button class="by" title={t.byAuthor(image.author.name)} aria-label={t.byAuthor(image.author.name)} onclick={() => showAuthor(image.author ?? undefined)}>
          <Avatar src={image.author.avatar} /><span>{image.author.name}</span>
        </button>
      {/if}
    </div>
  {/each}
  {#if list.loading && !list.images.length}
    {#each { length: 12 }}<div class="tile skeleton" style:aspect-ratio={slot.ratio}></div>{/each}
  {/if}
  <div class="message">
    {#if list.error}
      <p role="alert">{list.error}</p>
      <div class="row">
        <button class="pill" onclick={() => list.more()}><Icon name="refresh" />{i18n.t.retry}</button>
        <button class="pill" onclick={onsettings}><Icon name="settings" />{i18n.t.settings}</button>
      </div>
    {:else if list.loading}
      <p role="status" class={{ "hidden-text": !list.images.length }}>{t.loading}</p>
    {:else if list.empty}
      <EmptyState
        title={apart ? t.noOther : author?.name ? t.noneBy(author.name) : filtering ? t.noMatch : t.noneForGame}
        hint={filtering ? i18n.t.checkFilters : t.onlyNsfw}
        mascot={!apart}
      >
        {#if filtering}
          <button class="pill" onclick={showAll}><Icon name="close" />{i18n.t.showAll}</button>
        {:else if !apart}
          <button class="pill" disabled={importing} aria-busy={importing} onclick={pickImage}>
            <Icon name={importing ? "spinner" : "import"} />{i18n.t.import.title}
          </button>
        {/if}
      </EmptyState>
    {:else if list.hasMore}
      <button class="pill" onclick={() => list.more()}><Icon name="add" />{t.more}</button>
    {/if}
  </div>
</section>

{#if placing}
  <ImportDialog
    source={placing.source}
    slots={SLOTS.filter((id) => !isMissing(id))}
    start={placing.from && { slot: placing.from, crop: imported?.source?.crop, nsfw: imported?.nsfw }}
    onuse={use}
    onclose={() => (placing = undefined)}
  />
{/if}
{#if zoomed !== undefined}
  <Lightbox
    {game}
    icon={current("icon")}
    cover={current("portrait")}
    slot={i18n.t.slots[slot.id]}
    ratio={slot.ratio}
    kind={slot.id}
    images={list.images}
    hasMore={list.hasMore}
    loading={list.loading}
    error={list.error}
    onmore={() => list.more()}
    start={zoomed}
    chosenId={chosen[slot.id]?.id}
    onchoose={(image) => onchoose(slot.id, image)}
    onauthor={author ? undefined : showAuthor}
    onclose={() => (zoomed = undefined)}
  />
{/if}

<style>
  .import {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    padding: 10px 32px 4px 8px;
    font-size: 14px;
  }
  /* Un mot court garde un onglet large : sa bulle reste une gélule, jamais un rond. */
  .slots button {
    position: relative;
    min-width: 88px;
  }
  .sizes button {
    display: grid;
    place-items: center;
    width: 44px;
    padding: 0;
  }
  .filters {
    /* Le panneau des filtres passe au-dessus des images. */
    position: relative;
    z-index: 1;
  }
  /* Les filtres et la taille passent à la ligne ensemble quand la place manque. */
  .view {
    display: flex;
    align-items: center;
    margin-left: auto;
    gap: 6px 12px;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 12px;
    padding: 0 32px 0 8px;
  }
  .bar-box {
    flex: none;
    container-type: inline-size;
    /* Le panneau des filtres passe au-dessus des images. */
    position: relative;
    z-index: 1;
  }
  /* Tout reste sur une ligne dans une fenêtre de taille ordinaire : « Importer » puis « Filtres »
     perdent leur texte avant que les onglets soient serrés. Le français, plus long, le fait plus tôt. */
  @container (width < 970px) {
    .bar,
    .view {
      gap: 6px 8px;
    }
    .slots button {
      min-width: 72px;
      padding: 0 12px;
    }
  }
  @container (width < 900px) {
    :global(:lang(fr)) .import-button {
      width: 44px;
      padding: 0;
      gap: 0;
    }
    :global(:lang(fr)) .import-button .optional {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
  @container (width < 825px) {
    .import-button {
      width: 44px;
      padding: 0;
      gap: 0;
    }
    .import-button .optional {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
  @container (width < 800px) {
    :global(:lang(fr)) .filters :global(.pill) {
      padding: 0 13px;
      gap: 6px;
    }
    :global(:lang(fr)) .filters :global(.optional) {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
  @container (width < 724px) {
    .filters :global(.pill) {
      padding: 0 13px;
      gap: 6px;
    }
    .filters :global(.optional) {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }
  @container (630px <= width < 760px) {
    .slots button {
      min-width: 64px;
    }
  }
  @container (630px <= width < 720px) {
    .slots button {
      min-width: 60px;
      padding: 0 10px;
    }
  }
  :global(.compact) .results {
    --tile-min: calc(var(--tile) * 0.75);
  }
  :global(.compact) .bar,
  :global(.compact) .view {
    gap: 6px 8px;
  }
  .results {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(var(--tile-min, var(--tile)), 100%), 1fr));
    /* Chaque ligne garde la hauteur des images, même quand il y en a trop pour l'écran. */
    grid-auto-rows: max-content;
    align-content: start;
    align-items: start;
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
  .item {
    min-width: 0;
  }
  .by {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 100%;
    height: 32px;
    margin: 4px 0 -8px;
    border-radius: 10px;
    color: var(--muted);
    font-size: 13px;
  }
  .by span {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .by:hover {
    color: var(--text);
  }
  .by:hover span {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
  /* Dans le coin de l'onglet, à la place du point : la barre garde sa largeur et rien ne se décale. */
  .count {
    position: absolute;
    top: -3px;
    right: 1px;
    min-width: 16px;
    padding: 0 4px;
    border-radius: 8px;
    background: #3a404c;
    color: var(--text);
    font-size: 11px;
    font-weight: 600;
    line-height: 16px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .count.chosen {
    background: var(--accent);
    color: var(--bg);
  }
  .pick {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
  }
  .corner {
    position: absolute;
    top: 8px;
    right: 8px;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: rgb(10 12 16 / 0.8);
  }
  .corner:hover {
    background: #3a404c;
  }
  .zoom {
    opacity: 0;
  }
  .beside {
    right: 58px;
  }
  @media (hover: none) {
    .zoom {
      opacity: 1;
    }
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
  /* Entiers, et jamais agrandis : une icône de 32 pixels deviendrait floue. */
  :is(.logo, .icon) .tile :global(:is(img, video)) {
    object-fit: scale-down;
  }
  :is(.logo, .icon) .tile :global(canvas) {
    object-fit: contain;
  }
  .logo .pick {
    padding: 14px;
  }
  /* Un logo est souvent tout blanc ou tout noir : les deux se voient sur ce gris. */
  .logo .tile {
    background: #5d6573;
  }
  .badge {
    display: flex;
    align-items: center;
    gap: 5px;
    position: absolute;
    left: 8px;
    bottom: 8px;
    pointer-events: none;
    padding: 3px 9px;
    border-radius: 10px;
    background: rgb(10 12 16 / 0.8);
    font-size: 12px;
    font-weight: 600;
    transition: background-color 0.38s ease-in-out;
  }
  .badge :global(svg) {
    --size: 14px;
    stroke-width: 3;
  }
  .badge.pending {
    background: var(--accent);
    color: var(--bg);
  }
  .badge.steam {
    background: var(--done);
    color: var(--bg);
  }
  .dot {
    position: absolute;
    top: 5px;
    right: 8px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }
  .counted {
    background: none;
  }
  .skeleton {
    animation: pulse 1.4s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    to {
      opacity: 0.45;
    }
  }
  .message {
    grid-column: 1 / -1;
    display: grid;
    justify-items: start;
    gap: 12px;
  }
  /* Aucune image : le message se centre dans toute la zone, alignée sur la barre du dessus. */
  .results.none,
  .results.alone {
    display: flex;
    padding-right: 32px;
  }
  .results.none {
    align-items: stretch;
  }
  /* Il reste l'image déjà dans Steam ou importée : le message se centre à côté d'elle. */
  .results.alone {
    flex-wrap: wrap;
    align-items: center;
    align-content: flex-start;
  }
  .alone > .tile {
    flex: 0 1 var(--tile);
  }
  .none .message,
  .alone .message {
    flex: 1 1 220px;
    min-width: 0;
    display: flex;
  }
</style>
