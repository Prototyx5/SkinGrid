<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { SvelteMap, SvelteSet } from "svelte/reactivity";
  import type { GridImage } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import { isVideo } from "./media";
  import Media from "./Media.svelte";

  interface Props {
    images: GridImage[];
    start: number;
    chosenId?: number;
    onchoose: (image: GridImage) => void;
    onclose: () => void;
  }
  let { images, start, chosenId, onchoose, onclose }: Props = $props();

  const t = $derived(i18n.t.viewer);
  let dialog: HTMLDialogElement;
  let index = $state(untrack(() => start));
  /** Dernier sens de déplacement : la personne continue le plus souvent dans le même. */
  let forward = $state(true);
  const ready = new SvelteSet<number>();
  const failed = new SvelteSet<number>();
  /** Nombre de nouvelles demandes de chaque image : le changer recrée l'image dans la page. */
  const retries = new SvelteMap<number, number>();
  const image = $derived(images[index]);
  const status = $derived(ready.has(image.id) ? "ready" : failed.has(image.id) ? "failed" : "loading");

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
    return [...new Set([index, ...useful, ...kept])].sort((a, b) => a - b).map((place) => images[place]);
  });

  function move(step: number) {
    const next = index + step;
    if (next < 0 || next >= images.length) return;
    // Une image qui n'a pas pu se charger est redemandée quand la personne y revient.
    const { id } = images[next];
    if (failed.delete(id)) retries.set(id, (retries.get(id) ?? 0) + 1);
    forward = step > 0;
    index = next;
  }

  /** L'image retirée de la page devra être rechargée, même si le navigateur l'a encore en mémoire. */
  function forget(id: number) {
    return () => {
      ready.delete(id);
      failed.delete(id);
    };
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") move(-1);
    if (event.key === "ArrowRight") move(1);
  }

  onMount(() => dialog.showModal());
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Échap ferme déjà la fenêtre) -->
<dialog
  bind:this={dialog}
  {onclose}
  onkeydown={keydown}
  onclick={(event) => event.target === event.currentTarget && dialog.close()}
  aria-label={t.title}
>
  <div class="stage">
    <!-- La vignette, déjà chargée par la liste, tient la place de l'image en attendant. -->
    {#if status === "loading"}
      {#key image.id}<div class="thumb"><Media src={image.thumb} /></div>{/key}
    {/if}
    {#each loaded as each (`${each.id} ${retries.get(each.id)}`)}
      <img
        class={{ shown: each === image && status === "ready" }}
        src={each.url}
        alt={each === image ? t.position(index + 1, images.length) : ""}
        aria-hidden={each !== image}
        onload={() => ready.add(each.id)}
        onerror={() => failed.add(each.id)}
        {@attach () => forget(each.id)}
      />
    {/each}
    {#if status === "loading"}<p class="wait" role="status"><Icon name="spinner" />{t.loading}</p>{/if}
    {#if status === "failed"}<p role="alert">{t.failed}</p>{/if}
  </div>
  <div class="bar">
    <button class="pill" aria-disabled={index === 0} onclick={() => move(-1)} aria-label={t.previous} title={t.previous}>
      <Icon name="previous" />
    </button>
    <button class="pill" aria-disabled={index === images.length - 1} onclick={() => move(1)} aria-label={t.next} title={t.next}>
      <Icon name="next" />
    </button>
    <p title={image.author?.name}>
      {index + 1} / {images.length}{#if image.width}, {image.width} × {image.height}{/if}{#if image.author?.name}{t.author(image.author.name)}{/if}
    </p>
    <button
      class="pill primary choose"
      disabled={image.id === chosenId}
      onclick={() => {
        onchoose(image);
        dialog.close();
      }}><Icon name={image.id === chosenId ? "check" : "add"} />{image.id === chosenId ? t.chosen : t.choose}</button
    >
    <button class="pill" onclick={() => dialog.close()}><Icon name="close" />{i18n.t.close}</button>
  </div>
</dialog>

<style>
  dialog {
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 24px;
    border: 0;
    background: rgb(10 12 16 / 0.94);
    color: var(--text);
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .stage {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  .stage > :global(*) {
    grid-area: 1 / 1;
  }
  img,
  .thumb,
  .thumb > :global(*) {
    width: 100%;
    height: 100%;
    min-height: 0;
    object-fit: contain;
  }
  /* Cachée plutôt que transparente : une image animée ne tourne pas pour rien. */
  img:not(.shown) {
    visibility: hidden;
  }
  .wait {
    align-self: end;
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 12px;
    padding: 6px 14px;
    border-radius: 18px;
    background: rgb(10 12 16 / 0.8);
    font-size: 14px;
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
    display: flex;
    align-items: center;
    gap: 12px;
    width: min(860px, 100%);
    margin: 0 auto;
  }
  .bar .pill {
    flex: none;
  }
  /* Le bouton garde le focus au bout de la liste : les flèches du clavier marchent toujours. */
  .bar [aria-disabled="true"] {
    opacity: 0.45;
  }
  .bar p {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-align: center;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 14px;
    font-variant-numeric: tabular-nums;
  }
  /* « Choisir » et « Déjà choisie » occupent la même place. */
  .choose {
    min-width: 176px;
  }
</style>
