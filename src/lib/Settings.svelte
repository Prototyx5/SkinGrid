<script lang="ts">
  import { onMount } from "svelte";
  import AccountCard from "./AccountCard.svelte";
  import { errorMessage, getSetup, setLanguage, type Game, type Setup, type Slot } from "./api";
  import Brand from "./Brand.svelte";
  import type { Customs } from "./customs.svelte";
  import { dragScroll } from "./drag";
  import { i18n, languages, type Language } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import ImagesCard from "./ImagesCard.svelte";
  import KeyCard from "./KeyCard.svelte";
  import Morph from "./Morph.svelte";
  import Swap from "./Swap.svelte";
  import { unsaved } from "./unsaved.svelte";
  import UpdateSteps from "./UpdateSteps.svelte";
  import { updates, WAYS } from "./updates.svelte";

  interface Props {
    customs: Customs;
    games: Game[];
    /** Absent tant que la famille n'est pas connectée. */
    familyGames?: Game[];
    /** Applique toutes les images choisies. */
    onapply: () => Promise<void>;
    onsaved: (games: Game[], newAccount: boolean) => void;
    onopen: (game: Game, slot: Slot) => void;
    ontour: () => void;
    onclose: () => void;
  }
  let { customs, games, familyGames, onapply, onsaved, onopen, ontour, onclose }: Props = $props();

  const t = $derived(i18n.t.preferences);
  const known = $derived(new Map([...(familyGames ?? []), ...games].map((game) => [game.app_id, game])));
  let dialog: HTMLDialogElement;
  let setup = $state.raw<Setup>();
  let error = $state("");
  /** Cartes où une saisie n'est pas enregistrée. */
  let drafts = $state({ account: false, steam: false, grid: false });
  const dirty = $derived(Object.values(drafts).some(Boolean));
  $effect(() => {
    unsaved.settings = dirty;
    return () => (unsaved.settings = false);
  });
  /** Ce que la personne allait faire en quittant les réglages, en attente de sa réponse. */
  let leaving = $state<() => void>();

  function leave(action = () => {}) {
    if (dirty && !leaving) {
      leaving = action;
      return;
    }
    dialog.close();
    action();
  }

  function cancel(event: Event) {
    if (event.target !== dialog || !dirty) return;
    // Échap ne doit pas effacer une clé qui vient d'être collée.
    event.preventDefault();
    leave();
  }

  async function attempt(action: () => Promise<void>) {
    error = "";
    try {
      await action();
    } catch (e) {
      error = errorMessage(e);
    }
  }

  const choose = (language: Language) =>
    attempt(async () => {
      await setLanguage(language);
      i18n.language = language;
    });

  async function saved(result: Game[]) {
    const before = setup?.steam_id;
    setup = await getSetup();
    leaving = undefined;
    onsaved(result, setup.steam_id !== before);
  }

  /** Le bouton de recherche laisse sa place : le focus passe à celui qui le remplace. */
  function found(button: HTMLElement) {
    if (updates.answered) button.focus();
  }

  onMount(() => {
    dialog.showModal();
    attempt(async () => {
      setup = await getSetup();
    });
  });
</script>

<dialog bind:this={dialog} {onclose} oncancel={cancel} aria-labelledby="settings-title" {@attach dragScroll("y")}>
  <header>
    <Brand />
    {#if leaving}
      <div class="leaving" role="alert">
        <span>{t.unsaved}</span>
        <button class="pill" onclick={() => (leaving = undefined)}><Icon name="undo" />{t.stay}</button>
        <button class="pill danger" onclick={() => leave(leaving)}><Icon name="trash" />{t.discard}</button>
      </div>
    {:else}
      <button class="pill" onclick={() => leave()}><Icon name="close" />{t.close}</button>
    {/if}
  </header>
  <h2 id="settings-title">{i18n.t.settings}</h2>
  {#if error}<p role="alert" class="error">{error}</p>{/if}

  <div class="cards">
    {#if setup}
      <AccountCard {setup} games={games.length} family={familyGames?.length} bind:dirty={drafts.account} onsaved={saved} />
      <KeyCard kind="steam" {setup} bind:dirty={drafts.steam} onsaved={saved} />
      <KeyCard kind="grid" {setup} bind:dirty={drafts.grid} onsaved={saved} />
    {/if}

    <ImagesCard {customs} games={known} onopen={(game, slot) => leave(() => onopen(game, slot))} />

    <section class="other">
      <div>
        <h3><Icon name="language" />{t.language}</h3>
        <div class="tabs" role="group" aria-label={t.language}>
          {#each languages as { id, name } (id)}
            <button lang={id} aria-pressed={i18n.language === id} onclick={() => choose(id)}>{name}</button>
          {/each}
        </div>
      </div>

      <div>
        <h3><Icon name="play" /><span>{t.tour}<small>{t.tourTime}</small></span></h3>
        <button class="pill" onclick={() => leave(ontour)}><Icon name="next" />{t.startTour}</button>
      </div>

      <div>
        <h3>
          <Icon name="download" />
          <span>
            {i18n.t.update.title}
            <small>
              {i18n.t.update.version(updates.version)}{#if updates.checked && !updates.available && !updates.error}, {i18n.t.update.upToDate(i18n.time(updates.checked))}{/if}
            </small>
          </span>
        </h3>
        <div class="tabs" role="group" aria-label={i18n.t.update.title}>
          {#each WAYS as way (way)}
            <button aria-pressed={updates.way === way} onclick={() => (updates.way = way)}>{i18n.t.update.ways[way]}</button>
          {/each}
        </div>
        <small>{i18n.t.update.wayHelp[updates.way]}</small>
        {#if updates.stage}
          <UpdateSteps {onapply} />
        {:else if updates.available}
          <div class={["found", { fresh: updates.answered }]} role="status">
            <p>{i18n.t.update.available(updates.available.version)}</p>
            {#if !updates.available.writable && updates.way !== "site"}<small>{i18n.t.update.locked}</small>{/if}
          </div>
          <div class="row">
            {#if updates.available.writable && updates.way !== "site"}
              <button class="pill primary" {@attach found} onclick={() => updates.install()}>
                <Icon name="refresh" />{i18n.t.update.install}
              </button>
              <button class="pill" onclick={() => updates.openSite()}><Icon name="external" />{i18n.t.update.openSite}</button>
            {:else}
              <button class="pill primary" {@attach found} onclick={() => updates.openSite()}>
                <Icon name="external" />{i18n.t.update.openSite}
              </button>
            {/if}
          </div>
        {:else}
          <!-- Le résultat s'affiche là où la personne vient de cliquer. Le bouton garde sa largeur et le focus. -->
          <button
            class={["pill", "check", { fresh: updates.answered }]}
            aria-disabled={updates.checking}
            aria-busy={updates.checking}
            onclick={() => updates.search()}
          >
            <Swap id={String(updates.answered)} color={updates.answered ? "var(--done)" : "var(--text)"}>
              <Icon name={updates.checking ? "spinner" : updates.answered ? "check" : "refresh"} />
              <Morph text={updates.checking ? i18n.t.update.checking : updates.answered ? i18n.t.update.latest : i18n.t.update.check} />
            </Swap>
          </button>
          <p class="hidden-text" role="status">{updates.answered ? i18n.t.update.latest : ""}</p>
          {#if updates.error}<p role="alert">{i18n.t.update.failed} {updates.error}</p>{/if}
        {/if}
      </div>
    </section>
  </div>
</dialog>

<style>
  /* Les réglages prennent toute la fenêtre, comme le reste de l'app. */
  dialog {
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: var(--bg);
    color: var(--text);
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
  }
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 76px;
    padding: 0 32px;
    background: var(--bg);
  }
  .leaving {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    font-size: 14px;
  }
  h2 {
    padding: 4px 32px 16px;
    font-size: 32px;
    letter-spacing: -0.02em;
  }
  .error {
    padding: 0 32px 16px;
  }
  .cards {
    flex: 1 0 auto;
    grid-template-rows: auto minmax(400px, 1fr);
    padding: 0 32px 32px;
  }
  .cards > :global(section:nth-last-child(2)) {
    grid-column: span 2;
  }
  .cards .other {
    display: flex;
    flex-direction: column;
    padding-block: 4px;
  }
  .other > div {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    gap: 12px;
    padding-block: 16px;
    /* Un tiers de hauteur tombe rarement sur un pixel entier : son propre calque le ramène dessus. */
    will-change: transform;
  }
  .other > div + div {
    border-top: 1px solid var(--panel-edge);
  }
  .other h3 {
    align-items: flex-start;
    font-size: 16px;
  }
  .other h3 :global(svg) {
    /* Au milieu de la première ligne, même si la précision passe dessous. */
    margin-top: 3px;
  }
  /* Le titre et sa précision sont posés sur la même ligne de base. */
  .other h3 span {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    column-gap: 10px;
  }
  .other h3 small {
    font-size: 14px;
    font-weight: 400;
  }
  .other p {
    font-size: 14px;
  }
  .found {
    display: grid;
    gap: 6px;
  }
  .check {
    min-width: 240px;
  }
  .check.fresh,
  .check.fresh:hover {
    border-color: var(--done);
    color: var(--done);
  }
  /* Fenêtre étroite : les images prennent toute la largeur, le reste passe dessous sur une ligne. */
  @media (max-width: 1180px) {
    .cards {
      grid-template-rows: auto minmax(400px, 1fr) auto;
    }
    .cards > :global(section:nth-last-child(-n + 2)) {
      grid-column: 1 / -1;
    }
    .cards .other {
      flex-direction: row;
      gap: 20px;
    }
    .other > div {
      justify-content: flex-start;
    }
    .other > div + div {
      border-top: 0;
    }
  }
</style>
