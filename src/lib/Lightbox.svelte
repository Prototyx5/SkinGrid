<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import { fade } from "svelte/transition";
  import type { Author, Game, GridImage, Slot } from "./api";
  import Avatar from "./Avatar.svelte";
  import { drag } from "./drag";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import { isVideo } from "./media";
  import Media from "./Media.svelte";
  import Morph from "./Morph.svelte";
  import { coverSources, iconSources } from "./steam-images";
  import SteamImage from "./SteamImage.svelte";

  interface Props {
    game: Game;
    /** Icône et jaquette personnalisées du jeu, s'il en a. */
    icon?: string;
    cover?: string;
    /** Nom du type d'image. */
    slot: string;
    /** Forme habituelle de ce type, pour les images dont la taille n'est pas connue. */
    ratio: string;
    kind: Slot;
    images: GridImage[];
    /** Il reste des images à charger : une carte de plus, au bout, va chercher la suite. */
    hasMore: boolean;
    loading: boolean;
    /** Raison pour laquelle la suite n'a pas pu être chargée. */
    error: string;
    onmore: () => void;
    start: number;
    chosenId?: number;
    onchoose: (image: GridImage) => void;
    /** Montre les autres images de l'auteur. Absent quand elles sont déjà les seules montrées. */
    onauthor?: (author: Author) => void;
    onclose: () => void;
  }
  let { game, icon, cover, slot, ratio, kind, images, hasMore, loading, error, onmore, start, chosenId, onchoose, onauthor, onclose }: Props = $props();

  const t = $derived(i18n.t.viewer);
  let dialog: HTMLDialogElement;
  let width = $state(0);
  let height = $state(0);
  const places = $derived(images.length + (hasMore ? 1 : 0));
  let asked = $state(untrack(() => start));
  /** Si la suite n'apporte aucune image, la carte du bout disparaît et la dernière image revient. */
  const index = $derived(Math.min(asked, places - 1));
  /** Dernier sens de déplacement : la personne continue le plus souvent dans le même. */
  let forward = $state(true);
  const ready = new SvelteSet<number>();
  const failed = new SvelteSet<number>();
  /** Nombre de nouvelles demandes de chaque image : le changer recrée l'image dans la page. */
  const retries = new SvelteMap<number, number>();
  /** Rien au centre du carrousel quand il montre la carte « Charger plus ». */
  const image = $derived<GridImage | undefined>(images[index]);
  const author = $derived(image?.author);
  const status = $derived(!image || ready.has(image.id) ? "ready" : failed.has(image.id) ? "failed" : "loading");
  /** Image dont les couleurs éclairent le fond. */
  const light = $derived(image ?? images[images.length - 1]);

  // Arriver sur la carte du bout suffit. Une page sans nouvelle image en demande une autre.
  $effect(() => {
    if (!image && !loading && !error) untrack(onmore);
  });

  /**
   * Image affichée et voisines, déjà chargées quand la personne y arrive.
   * Les voisines attendent que l'image affichée soit là, pour ne pas la ralentir.
   * Une image animée pèse souvent plusieurs mégaoctets : seule la prochaine est chargée d'avance.
   */
  const loaded = $derived.by(() => {
    const step = forward ? 1 : -1;
    const near = status === "loading" ? [] : [index + step, index - step, index + 2 * step];
    const useful = near.filter((place, rank) => images[place] && (rank === 0 || !isVideo(images[place].thumb)));
    // Une image déjà là le reste, même animée : revenir en arrière est alors immédiat.
    const kept = [index - 1, index + 1].filter((place) => images[place] && ready.has(images[place].id));
    return [...new Set([index, ...useful, ...kept])].map((place) => images[place]).filter(Boolean);
  });

  /** Agrandit l'image autant que la place entre le titre et la barre le permet. */
  function size({ width: w, height: h }: GridImage) {
    const [x, y] = ratio.split("/").map(Number);
    const shape = w && h ? w / h : x / y;
    // Agrandie davantage, une petite image ne montrerait que ses pixels.
    const sharp = (kind === "logo" || kind === "icon") && w ? Math.max(w * 2, 128) : Infinity;
    const wide = Math.min(width * 0.72, Math.max(height - 216, 0) * shape, sharp);
    return { width: Math.round(wide), height: Math.round(wide / shape) };
  }

  const box = (place: number) => size(images[place] ?? images[images.length - 1]);

  /** Place de l'image `center`, au centre, et des voisines plus petites de chaque côté. */
  function arrange(center: number) {
    const row = new Map([[center, { distance: 0, scale: 1, x: 0 }]]);
    for (const side of [-1, 1]) {
      let edge = box(center).width / 2;
      for (const distance of [1, 2, 3]) {
        const place = center + side * distance;
        if (place < 0 || place >= places) break;
        const scale = distance === 1 ? 0.78 : 0.7;
        const half = (box(place).width * scale) / 2;
        const gap = Math.min(56, width * 0.03);
        row.set(place, { distance, scale, x: side * (edge + gap + half) });
        edge += gap + 2 * half;
      }
    }
    return row;
  }

  /** Distance dont la personne a tiré l'image du centre. Absente hors d'un glissé. */
  let pulled = $state<number>();
  /** Début du glissé, qui avance avec l'image du centre. */
  let pulledFrom = 0;

  /** Chemin à parcourir pour que la voisine de ce côté arrive au centre. Absent au bout de la liste. */
  const reach = (step: number) => {
    const next = arrange(index).get(index + step);
    return next && Math.abs(next.x);
  };

  /**
   * Image affichée au centre, et deux voisines de chaque côté. Celles d'après sont déjà
   * dans la page, transparentes : elles glissent à leur place au lieu d'apparaître d'un coup.
   * Pendant un glissé, chaque image est entre sa place actuelle et la suivante.
   */
  const cards = $derived.by(() => {
    const now = arrange(index);
    const step = pulled && pulled > 0 ? -1 : 1;
    const way = pulled ? reach(step) : undefined;
    const progress = way ? Math.min(Math.abs(pulled!) / way, 1) : 0;
    const then = progress ? arrange(index + step) : now;
    // Au bout de la liste, les images suivent à peine, pour montrer qu'il n'y a rien après.
    const shift = pulled && !way ? pulled * 0.2 : 0;
    return [...new Set([...now.keys(), ...then.keys()])]
      .sort((a, b) => a - b)
      .map((place) => {
        const [a, b] = [now.get(place) ?? then.get(place)!, then.get(place) ?? now.get(place)!];
        const image: GridImage | undefined = images[place];
        const distance = progress > 0.5 ? b.distance : a.distance;
        return {
          image,
          place,
          distance,
          scale: a.scale + (b.scale - a.scale) * progress,
          x: a.x + (b.x - a.x) * progress + shift,
          ...box(place),
          // Une voisine animée garde sa vignette : seule l'image du centre tourne en grand.
          sharp: !!image && ready.has(image.id) && (place === index || !isVideo(image.thumb)),
        };
      });
  });

  /** Les images suivent la souris, et la plus proche du centre y reste quand on la lâche. */
  function pull(view: HTMLElement) {
    drag(view, {
      axis: "x",
      accepts: (target) => !target.closest(".bar, .close"),
      onstart: () => {
        pulledFrom = 0;
        pulled = 0;
      },
      onmove(distance) {
        let rest = distance - pulledFrom;
        for (let way = reach(rest > 0 ? -1 : 1); way && Math.abs(rest) >= way; way = reach(rest > 0 ? -1 : 1)) {
          const side = Math.sign(rest);
          pulledFrom += side * way;
          rest -= side * way;
          move(-side);
        }
        pulled = rest;
      },
      onend(speed) {
        const rest = pulled ?? 0;
        pulled = undefined;
        // Un geste rapide suffit pour passer à la suivante, sauf s'il revient en arrière.
        const flick = Math.abs(speed) > 0.4;
        const step = (flick ? speed : rest) > 0 ? -1 : 1;
        const far = Math.abs(rest) > (reach(step) ?? Infinity) / 2;
        if (flick ? speed * rest > 0 : far) move(step);
      },
    });
  }

  /**
   * Les couleurs de la vignette, très floues, éclairent le fond. Le flou est fait une fois, sur une
   * toute petite image agrandie ensuite : un flou de la taille de la fenêtre coûterait à chaque pas.
   */
  function paint(canvas: HTMLCanvasElement) {
    const thumb = canvas.parentElement?.querySelector<HTMLImageElement | HTMLVideoElement>(".current .thumb > *");
    if (!thumb) return;
    const draw = () => {
      const context = canvas.getContext("2d");
      if (!context) return;
      const { width, height } = canvas;
      context.filter = `blur(${width / 12}px)`;
      // L'image dépasse du cadre, sinon ses bords s'effacent dans le flou.
      context.drawImage(thumb, -width / 4, -height / 4, width * 1.5, height * 1.5);
    };
    if (thumb instanceof HTMLVideoElement ? thumb.readyState >= 2 : thumb.complete && thumb.naturalWidth) return draw();
    const event = thumb instanceof HTMLVideoElement ? "loadeddata" : "load";
    thumb.addEventListener(event, draw, { once: true });
    return () => thumb.removeEventListener(event, draw);
  }

  function move(step: number) {
    const next = index + step;
    if (next < 0 || next >= places) return;
    // Ce qui n'a pas pu se charger est redemandé quand la personne y revient.
    const id = images[next]?.id;
    if (id === undefined) {
      if (error) onmore();
    } else if (failed.delete(id)) retries.set(id, (retries.get(id) ?? 0) + 1);
    forward = step > 0;
    asked = next;
  }

  // Une image retirée de la page devra être rechargée, même si le navigateur l'a encore en mémoire.
  $effect(() => {
    const ids = new Set(loaded.map(({ id }) => id));
    untrack(() => {
      for (const set of [ready, failed]) for (const id of set) if (!ids.has(id)) set.delete(id);
    });
  });

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") move(-1);
    if (event.key === "ArrowRight") move(1);
  }

  onMount(() => dialog.showModal());
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} onkeydown={keydown} />

{#snippet picture(image: GridImage, sharp: boolean)}
  <!-- La vignette, déjà chargée par la liste, tient la place de l'image en attendant. -->
  <span class={["thumb", { hidden: sharp }]}><Media src={image.thumb} /></span>
  {#if loaded.includes(image)}
    {#key retries.get(image.id)}
      <img
        class={{ full: true, hidden: !sharp }}
        src={image.url}
        alt=""
        onload={() => ready.add(image.id)}
        onerror={() => failed.add(image.id)}
      />
    {/key}
  {/if}
{/snippet}

{#snippet format()}
  <span>{slot}{#if image?.width}, {image.width} × {image.height}{/if}</span>
{/snippet}

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Échap ferme déjà la fenêtre) -->
<dialog
  bind:this={dialog}
  {onclose}
  onclick={(event) => event.target === event.currentTarget && dialog.close()}
  aria-label={t.title}
  {@attach pull}
>
  {#key light.id}
    <canvas class="glow" width="96" height="60" aria-hidden="true" transition:fade={{ duration: 300 }} {@attach paint}></canvas>
  {/key}
  <div class={["stage", { pulled: pulled !== undefined }]}>
    {#each cards as card (card.image?.id ?? "more")}
      <!-- Le clavier et les lecteurs d'écran passent par les flèches de la barre. -->
      <button
        class={["card", kind, { current: card.distance === 0, away: card.distance === 3, more: !card.image }]}
        style:width="{card.width}px"
        style:height="{card.height}px"
        style:transform="translate({Math.round((width - card.width) / 2 + card.x)}px, {Math.round((height - 48 - card.height) / 2)}px) scale({card.scale})"
        style:z-index={3 - card.distance}
        tabindex="-1"
        aria-hidden={card.distance > 0}
        aria-label={card.image ? t.position(card.place + 1, images.length) : t.more}
        onmousedown={(event) => event.preventDefault()}
        onclick={() => (card.distance ? move(card.place - index) : !card.image && error && onmore())}
      >
        {#if card.image}
          {@render picture(card.image, card.sharp)}
        {:else if loading}
          <Icon name="spinner" />{t.loading}
        {:else if error}
          <Icon name="warning" />{error}
        {:else}
          <Icon name="add" />{t.more}
        {/if}
      </button>
    {/each}
  </div>
  <h2>
    <span class="mark">
      <SteamImage sources={iconSources(game, icon)}>
        {#snippet missing()}<SteamImage sources={coverSources(game.app_id, cover)} />{/snippet}
      </SteamImage>
    </span>
    <span class="name">{game.name}</span>
  </h2>
  <button class="pill icon close" onclick={() => dialog.close()} aria-label={i18n.t.close} title={i18n.t.close}><Icon name="close" /></button>
  {#if status === "loading"}<p class="wait" role="status"><Icon name="spinner" />{t.loading}</p>{/if}
  {#if status === "failed"}<p class="wait" role="alert"><Icon name="warning" />{t.failed}</p>{/if}
  {#if !image}<p class="hidden-text" role="status">{error || t.loading}</p>{/if}
  <div class="bar">
    <button class="pill icon" aria-disabled={index === 0} onclick={() => move(-1)} aria-label={t.previous} title={t.previous}>
      <Icon name="previous" />
    </button>
    <p class="count">{#if image}{index + 1} / {images.length}{/if}</p>
    <!-- svelte-ignore a11y_autofocus (sans lui, le focus irait à une image du carrousel, qui peut quitter la page) -->
    <button class="pill icon" autofocus aria-disabled={index === places - 1} onclick={() => move(1)} aria-label={t.next} title={t.next}>
      <Icon name="next" />
    </button>
    {#if author?.name}
      <!-- Le même élément dans les deux cas : rien ne bouge d'une image à l'autre. -->
      <button
        class="about"
        disabled={!onauthor}
        title={onauthor ? i18n.t.images.byAuthor(author.name) : undefined}
        onclick={() => {
          dialog.close();
          if (author) onauthor?.(author);
        }}
      >
        <Avatar src={author.avatar} />
        <span class="texts"><span class="author">{author.name}</span>{@render format()}</span>
        {#if onauthor}<Icon name="next" />{/if}
      </button>
    {:else}
      <div class="about"><span class="texts">{@render format()}</span></div>
    {/if}
    {#if image || !error}
      <button
        class="pill primary choose"
        disabled={!image || image.id === chosenId}
        onclick={() => {
          if (image) onchoose(image);
          dialog.close();
        }}
        ><Icon name={image && image.id === chosenId ? "check" : "add"} /><Morph text={image && image.id === chosenId ? t.chosen : t.choose} /></button
      >
    {:else}
      <button class="pill primary choose" onclick={onmore}><Icon name="refresh" />{i18n.t.retry}</button>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    overflow: hidden;
    background: var(--bg);
    color: var(--text);
  }
  /* Les éléments posés sur la scène laissent passer les clics vers le fond, qui ferme la vue. */
  .glow,
  .stage {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  /* La scène garde pour elle l'ordre de ses images : leurs ombres restent derrière la barre. */
  .stage {
    isolation: isolate;
    overflow: clip;
  }
  .glow {
    width: 100%;
    height: 100%;
    opacity: 0.38;
  }
  .card {
    position: absolute;
    top: 0;
    left: 0;
    overflow: hidden;
    border-radius: 16px;
    box-shadow: 0 30px 80px rgb(0 0 0 / 0.5);
    pointer-events: auto;
    transition:
      transform 0.32s cubic-bezier(0.2, 0.7, 0.2, 1),
      filter 0.32s,
      opacity 0.32s;
  }
  /* Les images suivent la souris sans retard. */
  .pulled .card {
    cursor: grabbing;
    transition-property: filter, opacity;
  }
  .card:not(.current) {
    filter: brightness(0.45);
  }
  .card:not(.current):hover {
    filter: brightness(0.7);
  }
  /* Le même gris que dans la liste, pour les logos blancs comme pour les noirs. */
  .logo:not(.more) {
    background: #5d6573;
  }
  .logo :is(.full, .thumb) {
    padding: 5%;
  }
  .current {
    cursor: default;
  }
  .more {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 14px;
    padding: 24px;
    border: 1px solid rgb(255 255 255 / 0.3);
    background: rgb(18 21 27 / 0.9);
    font-size: 17px;
    font-weight: 600;
  }
  .more :global(svg) {
    --size: 30px;
  }
  /* Du texte, pas une image : plus assombri, il ne se lirait plus. */
  .card.more:not(.current) {
    filter: brightness(0.8);
  }
  .card.more:not(.current):hover {
    filter: none;
  }
  /* La première image de la suite prend la place de la carte en douceur. */
  @starting-style {
    .card {
      opacity: 0;
    }
  }
  .away {
    opacity: 0;
    pointer-events: none;
  }
  .full,
  .thumb,
  .thumb > :global(*) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  /* Cachée plutôt que transparente : une image animée ne tourne pas pour rien. */
  .hidden {
    visibility: hidden;
  }
  h2,
  .close {
    position: absolute;
    top: 24px;
  }
  h2 {
    left: 32px;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: calc(100% - 160px);
    height: 44px;
    font-size: 18px;
    pointer-events: none;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  /* La taille exacte des icônes de Steam : agrandies, elles seraient floues. Une jaquette est plus haute. */
  .mark {
    flex: none;
    width: 32px;
  }
  .mark:not(:has(img)) {
    display: none;
  }
  .mark :global(img) {
    display: block;
    width: 32px;
    min-height: 32px;
    max-height: 44px;
    border-radius: 6px;
    object-fit: cover;
  }
  .close {
    right: 32px;
  }
  .wait {
    position: absolute;
    z-index: 4;
    bottom: 148px;
    left: 50%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 16px;
    border-radius: 19px;
    background: rgb(10 12 16 / 0.85);
    font-size: 14px;
    translate: -50%;
    pointer-events: none;
    /* Une image presque prête ne fait pas clignoter ce message. */
    animation-name: appear;
    animation-duration: 0.15s;
    animation-delay: 0.3s;
    animation-fill-mode: backwards;
  }
  @keyframes appear {
    from {
      opacity: 0;
    }
  }
  /* Le texte prend la place qui reste : les boutons ne bougent pas avec la longueur du pseudo. */
  .bar {
    position: absolute;
    bottom: 32px;
    left: calc(50% - 360px);
    display: flex;
    align-items: center;
    width: 720px;
    height: 72px;
    padding: 0 13px;
    border: 1px solid rgb(255 255 255 / 0.14);
    border-radius: 36px;
    background: rgb(18 21 27 / 0.9);
  }
  .bar .pill {
    flex: none;
  }
  .bar .icon {
    border-color: transparent;
    background: rgb(255 255 255 / 0.08);
  }
  .bar .icon:not([aria-disabled="true"]):hover {
    background: rgb(255 255 255 / 0.16);
  }
  /* Le bouton garde le focus au bout de la liste : les flèches du clavier marchent toujours. */
  .bar .icon[aria-disabled="true"] {
    opacity: 0.45;
  }
  .count {
    flex: none;
    width: 96px;
    text-align: center;
    font-size: 15px;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }
  .about {
    --avatar: 36px;
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 52px;
    margin: 0 12px 0 8px;
    padding: 0 14px 0 8px;
    border-radius: 26px;
    color: var(--muted);
    font-size: 13px;
    text-align: left;
  }
  .about:disabled {
    opacity: 1;
  }
  button.about:not(:disabled):hover {
    background: rgb(255 255 255 / 0.1);
  }
  .texts {
    flex: 1;
    min-width: 0;
  }
  .texts span {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .texts .author {
    color: var(--text);
    font-size: 15px;
    font-weight: 600;
  }
  /* « Choisir » et « Déjà choisie » occupent la même place. */
  .choose {
    width: 176px;
  }
</style>
