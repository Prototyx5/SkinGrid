<script lang="ts">
  import { errorMessage, type Game, type Slot } from "./api";
  import { ratioOf } from "./crop";
  import type { Customs } from "./customs.svelte";
  import { dragScroll } from "./drag";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import LinkedText from "./LinkedText.svelte";
  import Media from "./Media.svelte";
  import { arrange } from "./mosaic";
  import ResetImages from "./ResetImages.svelte";
  import RestartSteam from "./RestartSteam.svelte";
  import Switch from "./Switch.svelte";

  interface Props {
    customs: Customs;
    /** Jeux que l'app sait ouvrir. */
    games: Map<number, Game>;
    onopen: (game: Game, slot: Slot) => void;
  }
  let { customs, games, onopen }: Props = $props();

  const t = $derived(i18n.t.preferences);
  let saving = $state(false);
  let error = $state("");
  let resetting = $state(false);

  /** Les images d'un même jeu se suivent, et les jeux que l'app ne connaît pas viennent en dernier. */
  const images = $derived(
    customs.images
      .map(({ app_id, slot }) => ({ app_id, slot, game: games.get(app_id), url: customs.url(app_id, slot)! }))
      .sort((a, b) =>
        a.game && b.game ? a.game.name.localeCompare(b.game.name) : Number(!a.game) - Number(!b.game) || a.app_id - b.app_id,
      ),
  );
  /** Fermée à chaque ouverture des réglages. */
  let open = $state(false);
  let toggled = false;
  function toggle() {
    toggled = true;
    open = !open;
  }
  /** Le bouton cliqué laisse sa place à l'autre : le focus passe à celui-ci. */
  function take(button: HTMLElement) {
    if (toggled) button.focus();
  }
  let box = $state<DOMRectReadOnly>();
  const lines = $derived(
    arrange(images.map(({ slot }) => ratioOf(slot)), Math.floor(box?.width ?? 0)).map(({ height, tiles }) => ({
      height,
      tiles: tiles.map(({ index, width }) => ({ ...images[index], width })),
    })),
  );

  async function setKeep(keep: boolean) {
    saving = true;
    error = "";
    try {
      await customs.setKeep(keep);
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }
</script>

<section aria-label={t.images}>
  <h3><Icon name="image" />{t.images}</h3>
  {#if customs.error}
    <p role="alert">{customs.error}</p>
  {:else if images.length}
    <div class="found">
      <p class="muted"><LinkedText text={t.found(images.length, customs.games)} /></p>
      {#if open}
        <button class="pill small" aria-expanded="true" {@attach take} onclick={toggle}><Icon name="hide" />{t.hideImages}</button>
      {/if}
    </div>
  {/if}

  {#if images.length && !open}
    <button class="closed" aria-expanded="false" {@attach take} onclick={toggle}><Icon name="show" />{t.showImages}</button>
  {:else}
    <div class="mosaic" {@attach dragScroll("y")}>
      <div bind:contentRect={box}>
        {#each lines as { height, tiles }, index (index)}
          <div class="line" style:height="{height}px">
            {#each tiles as { app_id, slot, game, url, width } (`${app_id} ${slot}`)}
              {#if game}
                <button
                  class={slot}
                  style:width="{width}px"
                  aria-label={t.imageOf(i18n.t.slots[slot], game.name)}
                  title={t.imageOf(i18n.t.slots[slot], game.name)}
                  onclick={() => onopen(game, slot)}
                >
                  <Media src={url} />
                </button>
              {:else}
                <span class={slot} style:width="{width}px" title={t.unknownGame}><Media src={url} alt={t.unknownGame} /></span>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
      {#if !images.length && !customs.error}<p class="muted">{t.noImages}</p>{/if}
    </div>
  {/if}

  {#if error}<p role="alert">{error}</p>{/if}
  {#if customs.removalError}<p role="alert">{customs.removalError}</p>{/if}
  <div role="status" class="removal">
    {#if customs.removal}
      <p class="muted">{i18n.t.removal.message(customs.removal)}</p>
      {#if customs.removal.removed}
        <button class="pill" disabled={customs.removing} onclick={customs.undoRemoval}>
          <Icon name="undo" />{i18n.t.removal.undo}
        </button>
      {/if}
    {:else if images.length && !customs.summary.total}
      <p class="muted">{i18n.t.reset.onlyNonSteam}</p>
    {/if}
  </div>

  <div class="foot">
    <div class="option">
      <Switch bind:checked={() => customs.keep, setKeep} disabled={saving} label={t.keep} />
      <small>{t.keepHelp}</small>
    </div>
    <div class="option">
      <Switch bind:checked={() => customs.blur, customs.setBlur} label={t.blur} />
      <small>{t.blurHelp}</small>
      {#if customs.checkError}
        <p role="alert">{customs.checkError}</p>
        <button class="pill" onclick={customs.checkNsfw}><Icon name="refresh" />{i18n.t.retry}</button>
      {:else if customs.blur && !customs.error}
        <small role="status">{customs.unchecked ? t.blurChecking(customs.unchecked) : t.blurred(customs.blurred)}</small>
      {/if}
    </div>
    {#if !customs.error}
      <div class="row">
        <RestartSteam />
        <button class="pill danger" disabled={!customs.summary.total || customs.removing} onclick={() => (resetting = true)}>
          <Icon name="trash" />{i18n.t.reset.open}
        </button>
      </div>
    {/if}
  </div>
</section>
{#if resetting}<ResetImages {customs} onclose={() => (resetting = false)} />{/if}

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .muted {
    font-size: 14px;
    color: var(--muted);
  }
  .found {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 16px;
    min-height: 36px;
  }
  /* À la place exacte des images : rien ne bouge quand elles s'affichent. */
  .closed {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 10px;
    min-height: 128px;
    border: 1px solid var(--panel-edge);
    border-radius: 14px;
    background: #171b22;
    font-size: 14px;
    font-weight: 600;
  }
  .closed:hover {
    border-color: #fff;
  }
  .mosaic {
    /* Sa hauteur vient de la carte, pas du nombre d'images : au-delà, elle défile. */
    contain: size;
    flex: 1;
    min-height: 128px;
    /* Laisse la place au contour de l'image choisie au clavier, et à la barre de défilement dans la marge de la carte. */
    margin: -6px -16px -6px -6px;
    padding: 6px;
    scrollbar-gutter: stable;
    overflow-y: auto;
  }
  .line {
    display: flex;
    gap: 12px;
  }
  .line + .line {
    margin-top: 12px;
  }
  .line > :is(button, span) {
    flex: none;
    border-radius: 8px;
    overflow: hidden;
    background: #21252d;
  }
  .line > button:hover {
    box-shadow: 0 0 0 2px #fff;
  }
  .mosaic :global(:is(img, video)) {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .mosaic .logo {
    padding: 10px;
    background: #5d6573;
  }
  .mosaic :is(.logo, .icon) :global(:is(img, video)) {
    object-fit: scale-down;
  }
  .mosaic :is(.logo, .icon) :global(canvas) {
    object-fit: contain;
  }
  .removal {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .removal:empty {
    display: none;
  }
  .removal p {
    flex: 1 1 260px;
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-start;
    justify-content: space-between;
    gap: 12px 24px;
  }
  .option {
    flex: 1 1 280px;
  }
  .option small {
    display: block;
  }
  .option > :is([role], .pill) {
    margin-top: 6px;
  }
  .option [role="status"] {
    color: var(--text);
  }
  .row {
    align-items: center;
  }
</style>
