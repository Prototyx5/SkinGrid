<script lang="ts">
  import type { Snippet } from "svelte";
  import { fly } from "svelte/transition";
  import type { Game } from "./api";
  import Cover from "./Cover.svelte";
  import { dragScroll } from "./drag";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    title: string;
    games: Game[];
    /** Affiché quand la liste est vide. */
    empty: Snippet;
    /** Filtres affichés sous le titre de la grande bibliothèque. */
    controls: Snippet;
    selected?: Game;
    /** Vrai si une image est choisie pour ce jeu sans être appliquée. */
    pending: (game: Game) => boolean;
    /** Adresse de la jaquette personnalisée d'un jeu, s'il en a une. */
    customCover: (game: Game) => string | undefined;
    wide: boolean;
    /** La petite liste, qui n'a pas la place des filtres, signale qu'il y en a un. */
    filtered: boolean;
    onselect: (game: Game) => void;
    onresize: (wide: boolean) => void;
    /** Présent quand la famille est connectée. */
    onlogout?: () => void;
  }
  let {
    title,
    games,
    empty,
    controls,
    selected,
    pending,
    customCover,
    wide,
    filtered,
    onselect,
    onresize,
    onlogout,
  }: Props = $props();

  const t = $derived(i18n.t.library);
  const motion = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 240;

  /** Garde le jeu choisi visible quand la bibliothèque change de forme. */
  function showSelected(list: HTMLElement) {
    list.querySelector('[aria-pressed="true"]')?.scrollIntoView({ block: "center", inline: "center" });
  }

  /** Un jeu ouvert depuis les réglages peut être loin dans la liste. */
  let shelf = $state<HTMLElement>();
  $effect(() => {
    if (selected) shelf?.querySelector('[aria-pressed="true"]')?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });

  /** La molette fait défiler la petite liste, qui est horizontale. */
  function wheel(event: WheelEvent & { currentTarget: HTMLElement }) {
    if (event.deltaX === 0 && !event.shiftKey) event.currentTarget.scrollLeft += event.deltaY;
  }
</script>

{#snippet mark(game: Game)}
  {#if pending(game)}<i class="mark" title={t.pending}><span class="hidden-text">{t.pending}</span></i>{/if}
{/snippet}

{#if wide}
  <section class="wide" data-tour="library" aria-label={title} in:fly={{ x: -40, duration: motion }}>
    <div class="heading">
      <h2>{title}</h2>
      <span role="status">{i18n.number(games.length)}</span>
      <div class="actions">
        {#if onlogout}<button class="pill" onclick={onlogout}><Icon name="signOut" />{t.logOut}</button>{/if}
        <button class="pill" aria-expanded="true" onclick={() => onresize(false)}>
          <Icon name="shrink" />{t.collapse}
        </button>
      </div>
    </div>
    <div class="controls">{@render controls()}</div>
    <div class={["covers", { none: !games.length }]} bind:this={shelf} {@attach showSelected} {@attach dragScroll("y")}>
      {#each games as game (game.app_id)}
        <button
          class="game"
          title={game.name}
          aria-pressed={game.app_id === selected?.app_id}
          onclick={() => onselect(game)}
        >
          <span class="art"><Cover appId={game.app_id} name={game.name} custom={customCover(game)} />{@render mark(game)}</span>
          <span class="name">{game.name}</span>
          {#if game.owners?.length}<span class="owners">{game.owners.join(", ")}</span>{/if}
        </button>
      {:else}
        <div class="empty">{@render empty()}</div>
      {/each}
    </div>
  </section>
{:else}
  <section class="strip" data-tour="library" aria-label={title} in:fly={{ y: -16, duration: motion }}>
    <button class="grow" aria-expanded="false" onclick={() => onresize(true)}>
      <Icon name="expand" />{t.expand}
      {#if filtered}<small>{t.filtered}</small>{/if}
    </button>
    <div class="thumbs" bind:this={shelf} {@attach showSelected} {@attach dragScroll("x")} onwheel={wheel}>
      {#each games as game (game.app_id)}
        <button
          class="thumb"
          title={game.name}
          aria-label={game.name}
          aria-pressed={game.app_id === selected?.app_id}
          onclick={() => onselect(game)}
        >
          <Cover appId={game.app_id} name={game.name} custom={customCover(game)} />
          {@render mark(game)}
        </button>
      {:else}
        <div class="empty">{@render empty()}</div>
      {/each}
    </div>
  </section>
{/if}

<style>
  .wide {
    grid-area: library;
    /* Le panneau des filtres peut dépasser d'une liste étroite : il passe devant le jeu ouvert. */
    z-index: 3;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding-left: 32px;
    container-type: inline-size;
  }
  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 12px;
    padding: 18px 32px 8px 0;
  }
  h2 {
    font-size: 32px;
    letter-spacing: -0.02em;
  }
  .heading span {
    color: var(--muted);
  }
  /* Liste étroite : le titre, le nombre et « Réduire » restent sur une ligne. */
  @container (max-width: 360px) {
    .heading {
      column-gap: 8px;
    }
    h2 {
      font-size: 26px;
    }
  }
  .actions {
    display: flex;
    gap: 8px;
    margin-left: auto;
    align-self: center;
  }
  .covers {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    align-content: start;
    gap: 22px 18px;
    margin-left: -8px;
    padding: 8px 22px 32px 8px;
  }
  /* Les jeux hors de l'écran ne sont pas dessinés : les grandes bibliothèques restent fluides. */
  .game {
    content-visibility: auto;
    contain-intrinsic-size: auto 260px;
    min-width: 0;
    text-align: left;
    /* Laisse la place au contour, que content-visibility couperait. */
    margin: -8px;
    padding: 8px;
  }
  .mark {
    position: absolute;
    top: 8px;
    right: 8px;
    width: 14px;
    height: 14px;
    border: 2px solid var(--bg);
    border-radius: 50%;
    background: var(--accent);
  }
  .art {
    position: relative;
    display: block;
    border-radius: 12px;
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
  }
  .game[aria-pressed="true"] .art {
    box-shadow: 0 0 0 3px var(--bg), 0 0 0 6px #fff;
  }
  .name {
    margin-top: 10px;
    font-size: 14px;
    font-weight: 600;
  }
  .owners {
    font-size: 12px;
    color: var(--muted);
  }
  .name,
  .owners {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .strip {
    grid-area: strip;
    min-width: 0;
    display: flex;
    padding: 5px 0 0 32px;
  }
  /* Seuls les jeux défilent : le bouton Agrandir reste à côté, sans les recouvrir. */
  .thumbs {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: flex-start;
    gap: 14px;
    overflow-x: auto;
    margin-left: 8px;
    padding: 8px 32px 8px 8px;
  }
  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 0 32px 6px 0;
    font-size: 13px;
  }
  .thumb,
  .grow {
    flex: none;
    width: 74px;
    height: 111px;
    border-radius: 8px;
  }
  .thumb {
    position: relative;
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
  }
  /* Le cadre est dans la jaquette : autour, il la rendrait plus grande que ses voisines et que « Agrandir ». */
  .thumb[aria-pressed="true"]::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 3px solid #fff;
    border-radius: inherit;
    box-shadow: inset 0 0 0 2px var(--bg);
  }
  .grow {
    display: grid;
    place-content: center;
    justify-items: center;
    gap: 8px;
    /* Au même niveau que les jaquettes, que leur liste défile ou non. */
    margin-top: 8px;
    background: #2f3643;
    box-shadow: 0 4px 14px rgb(0 0 0 / 0.35);
    font-size: 12px;
    font-weight: 600;
  }
  .grow:hover {
    background: #414a5b;
  }
  /* Le message se centre dans toute la place des jeux, alignée sur le titre et les boutons. */
  .none {
    display: flex;
    padding-right: 32px;
  }
  .empty {
    flex: 1;
    min-width: 0;
    display: flex;
  }
  .thumbs .empty {
    height: 111px;
  }
</style>
