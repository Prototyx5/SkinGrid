<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import {
    applyImages,
    errorMessage,
    openUpdate,
    restoreImages,
    saveImages,
    SLOTS,
    type Choice,
    type Filters,
    type Game,
    type GridImage,
    type Slot,
    type Update,
  } from "./api";
  import Brand from "./Brand.svelte";
  import Cover from "./Cover.svelte";
  import { Coverage } from "./coverage.svelte";
  import { Customs } from "./customs.svelte";
  import { Family } from "./family.svelte";
  import Help from "./Help.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import Library from "./Library.svelte";
  import Media from "./Media.svelte";
  import { readChoice, readFlag, readNumber, writeChoice, writeFlag, writeNumber } from "./preferences";
  import { normalize } from "./search";
  import Settings from "./Settings.svelte";
  import { heroSources } from "./steam-images";
  import Splitter from "./Splitter.svelte";
  import SteamImage from "./SteamImage.svelte";
  import Switch from "./Switch.svelte";
  import Tour from "./Tour.svelte";
  import { updates } from "./updates.svelte";

  interface Props {
    games: Game[];
    loading: boolean;
    error: string;
    onrefresh: () => void;
    /** Le compte ou les clés ont changé dans les réglages. */
    onsaved: (games: Game[]) => void;
  }
  interface Notice {
    text: string;
    failed?: boolean;
  }
  let { games, loading, error, onrefresh, onsaved }: Props = $props();

  /** Jeux à afficher selon leurs images personnalisées : tous, sans aucune, ou sans une en particulier. */
  const CHANGES = ["all", "none", ...SLOTS] as const;

  const t = $derived(i18n.t);

  let query = $state("");
  let picked = $state.raw<Game>();
  /** Change à chaque clic sur un jeu, même déjà affiché : ses images repartent du premier onglet. */
  let visit = $state(0);
  let wide = $state(readFlag("wide_library", true));

  const LIBRARY_MIN = 340;
  /** Largeur laissée à la partie de droite. */
  const MAIN_MIN = 560;
  let windowWidth = $state(innerWidth);
  /** Largeur choisie pour la liste des jeux. Sans choix, elle suit la fenêtre. */
  let chosenWidth = $state(readNumber("library_width"));
  const libraryMax = $derived(Math.max(LIBRARY_MIN, windowWidth - MAIN_MIN));
  const libraryWidth = $derived(
    Math.round(
      Math.max(LIBRARY_MIN, Math.min(chosenWidth ?? Math.max(340, Math.min(windowWidth * 0.384, 552)), libraryMax)),
    ),
  );

  function resizeLibrary(value?: number) {
    chosenWidth = value;
    writeNumber("library_width", value);
  }

  let choices = $state.raw<Record<number, Partial<Record<Slot, GridImage>>>>({});

  let filters = $state<Filters>({
    nsfw_only: readFlag("nsfw_only", false),
    animated: readFlag("animated", true),
  });
  let onlyCovered = $state(readFlag("only_covered", false));
  let changes = $state(readChoice("changes", CHANGES));

  let settings = $state(false);
  /** Au premier lancement, la visite est seulement proposée. */
  let tour = $state<"offer" | "start" | undefined>(readFlag("tour_seen", false) ? undefined : "offer");

  const coverage = new Coverage();
  const customs = new Customs();
  const family = new Family();
  let source = $state<"mine" | "family">("mine");
  let working = $state<"apply" | "save" | "restore">();
  let notice = $state<Notice>();

  const owned = $derived(new Set(games.map((game) => game.app_id)));
  const familyGames = $derived(family.games?.filter((game) => !owned.has(game.app_id)) ?? []);
  const listed = $derived(source === "mine" ? games : familyGames);
  const indexed = $derived(listed.map((game) => ({ game, key: normalize(game.name) })));
  const visible = $derived.by(() => {
    const words = normalize(query).split(" ");
    return indexed
      .filter(({ key }) => words.every((word) => key.includes(word)))
      .map(({ game }) => game)
      .filter((game) => !onlyCovered || coverage.has(game.app_id))
      .filter((game) => {
        if (changes === "all") return true;
        return changes === "none" ? !customs.changed(game.app_id) : !customs.has(game.app_id, changes);
      });
  });
  const selected = $derived(picked ?? games[0]);
  const chosen = $derived(choices[selected?.app_id] ?? {});

  const customHero = $derived(selected && customs.url(selected.app_id, "hero"));
  const selection = $derived<Choice[]>(
    Object.entries(chosen).flatMap(([slot, image]) => (image ? [{ slot: slot as Slot, url: image.url }] : [])),
  );

  function show(value: "mine" | "family") {
    source = value;
    if (value === "family" && !family.games) family.load();
  }

  function select(game: Game) {
    picked = game;
    visit++;
    notice = undefined;
  }

  function refresh() {
    onrefresh();
    customs.load();
    if (family.games) family.load();
  }

  /** Lance une action sur le jeu affiché et annonce son résultat. */
  async function run(kind: NonNullable<typeof working>, action: () => Promise<string | undefined>) {
    working = kind;
    notice = undefined;
    const game = selected.app_id;
    let result: Notice | undefined;
    try {
      const text = await action();
      result = text ? { text } : undefined;
    } catch (e) {
      result = { text: errorMessage(e), failed: true };
    } finally {
      working = undefined;
    }
    if (game === selected.app_id) notice = result;
  }

  const apply = () =>
    run("apply", async () => {
      await applyImages(selected.app_id, selection);
      await customs.load();
      return t.game.applied;
    });

  const save = () =>
    run("save", async () => {
      const folder = await saveImages(selected.name, selection);
      return folder ? t.game.downloaded(folder) : undefined;
    });

  const restore = () =>
    run("restore", async () => {
      const id = selected.app_id;
      await restoreImages(id);
      choices = { ...choices, [id]: {} };
      await customs.load();
      return t.game.restored;
    });

  const hint = $derived(selection.length ? undefined : t.game.chooseFirst);

  const checkCoverage = () =>
    coverage.check(
      listed.map((game) => game.app_id),
      $state.snapshot(filters),
    );

  $effect(() => {
    writeFlag("nsfw_only", filters.nsfw_only);
    writeFlag("animated", filters.animated);
    writeFlag("only_covered", onlyCovered);
    writeChoice("changes", changes);
  });

  $effect(() => {
    // Dépend du filtre, des jeux listés et des filtres d'images.
    if (onlyCovered) {
      const ids = listed.map((game) => game.app_id);
      const wanted = $state.snapshot(filters);
      untrack(() => coverage.check(ids, wanted));
    } else untrack(() => coverage.stop());
  });

  onMount(() => customs.load());

  const putBackGames = $derived.by(() => {
    const names = new Map([...games, ...(family.games ?? [])].map((game) => [game.app_id, game.name]));
    const known = [...new Set(customs.putBack.map((place) => names.get(place.app_id)))].filter((name) => name !== undefined);
    return known.length > 4 ? [...known.slice(0, 4), "…"] : known;
  });

  function endTour() {
    tour = undefined;
    writeFlag("tour_seen", true);
  }

  function resize(value: boolean) {
    wide = value;
    writeFlag("wide_library", value);
  }

  function choose(slot: Slot, image: GridImage | undefined) {
    choices = { ...choices, [selected.app_id]: { ...chosen, [slot]: image } };
    notice = undefined;
  }
</script>

<svelte:window bind:innerWidth={windowWidth} />

<div class={["showcase", { wide }]} style:--library="{libraryWidth}px">
  <div class="backdrop" aria-hidden="true">
    {#if selected}
      {#key `${selected.app_id} ${chosen.hero?.url ?? customHero}`}
        <div transition:fade={{ duration: 200 }}>
          {#if chosen.hero}
            <img src={chosen.hero.url} alt="" />
          {:else}
            <SteamImage sources={heroSources(selected.app_id, customHero)} />
          {/if}
        </div>
      {/key}
    {/if}
  </div>

  <header>
    <Brand />
    <label>
      <Icon name="search" />
      <input type="search" bind:value={query} placeholder={t.header.search} aria-label={t.header.search} />
    </label>
    <div class="tabs" role="group" aria-label={t.header.library} data-tour="source">
      <button aria-pressed={source === "mine"} onclick={() => show("mine")}>{t.header.mine}</button>
      <button aria-pressed={source === "family"} onclick={() => show("family")}>{t.header.family}</button>
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="actions">
      <Help label={t.header.about} text={t.header.source} />
      <button class="pill" onclick={refresh} disabled={loading}>
        {loading ? t.header.refreshing : t.header.refresh}
      </button>
      <button class="pill" data-tour="settings" onclick={() => (settings = true)}>{t.settings}</button>
    </div>
  </header>

  <Library
    title={source === "mine" ? t.header.mine : t.header.family}
    filtered={onlyCovered || changes !== "all"}
    games={visible}
    {selected}
    {wide}
    customCover={(game) => customs.url(game.app_id, "portrait")}
    onlogout={source === "family" && family.games && !family.busy ? () => family.logOut() : undefined}
    onselect={select}
    onresize={resize}
  >
    {#snippet controls()}
      <label class="changes">
        {t.library.changes}
        <select bind:value={changes}>
          <option value="all">{t.library.all}</option>
          <option value="none">{t.library.unchanged}</option>
          {#each SLOTS as slot (slot)}<option value={slot}>{t.library.without[slot]}</option>{/each}
        </select>
      </label>
      <Switch bind:checked={onlyCovered} label={t.library.onlyCovered} />
      {#if changes !== "all" && customs.error}<span role="alert">{customs.error}</span>{/if}
      {#if coverage.error}
        <span role="alert">{coverage.error}</span>
        <button class="pill" onclick={checkCoverage}>{t.retry}</button>
      {:else if coverage.remaining}
        <span role="status">{t.library.toCheck(i18n.number(coverage.remaining))}</span>
      {/if}
    {/snippet}
    {#snippet empty()}
      {#if source === "mine" || family.games}
        <p>
          {listed.length
            ? coverage.remaining
              ? t.library.searching
              : t.library.noMatch
            : source === "mine"
              ? t.library.noGames
              : t.library.noFamilyGames}
        </p>
      {:else if family.busy}
        <p role="status">{t.family.loading}</p>
      {:else}
        <div class="connect">
          {#if family.error}<p role="alert">{family.error}</p>{/if}
          <p>{t.family.invite}</p>
          <button class="pill primary" onclick={() => family.load(true)}>{t.family.logIn}</button>
        </div>
      {/if}
    {/snippet}
  </Library>
  {#if wide}
    <div class="splitter">
      <Splitter
        label={t.library.resize}
        width={libraryWidth}
        min={LIBRARY_MIN}
        max={libraryMax}
        onresize={resizeLibrary}
        onreset={() => resizeLibrary()}
      />
    </div>
  {/if}

  {#if selected}
    <main>
      <div class="title">
        <div class="chosen">
          {#if chosen.portrait}
            {#key chosen.portrait.id}<Media src={chosen.portrait.url} alt={t.game.chosenGrid} />{/key}
          {:else}
            <Cover
              appId={selected.app_id}
              name={selected.name}
              custom={customs.url(selected.app_id, "portrait")}
            />
          {/if}
        </div>
        <div class="text">
          <h1 title={selected.name}>{selected.name}</h1>
          <div class="row" data-tour="actions">
            <button class="pill primary" disabled={!selection.length || !!working} title={hint} onclick={apply}>
              <Icon name="check" />{working === "apply" ? t.game.applying : t.game.apply}
            </button>
            <button class="pill" disabled={!selection.length || !!working} title={hint} onclick={save}>
              <Icon name="download" />{working === "save" ? t.game.downloading : t.game.download}
            </button>
            {#if customs.restorable(selected.app_id)}
              <button class="pill" disabled={!!working} onclick={restore}>
                <Icon name="undo" />{working === "restore" ? t.game.restoring : t.game.restore}
              </button>
            {/if}
          </div>
          <p class="notice" role={notice?.failed ? "alert" : "status"}>{notice?.text ?? ""}</p>
        </div>
      </div>
      {#key `${selected.app_id} ${visit}`}
        <Gallery
          game={selected}
          bind:filters
          {chosen}
          current={(slot) => customs.url(selected.app_id, slot)}
          onchoose={choose}
          onsettings={() => (settings = true)}
        />
      {/key}
    </main>
  {/if}

  <div class="toasts">
    {#if customs.keepError}
      <div class="toast">
        <p role="alert">{t.putBack.failed(customs.keepError)}</p>
        <button class="pill" onclick={() => (customs.keepError = "")}>{t.close}</button>
      </div>
    {/if}
    {#if customs.putBack.length}
      <div class="toast">
        <p role="status">{t.putBack.message(customs.putBack.length, putBackGames)}</p>
        <button class="pill" onclick={() => customs.takeOff()}>{t.putBack.remove}</button>
        <button class="pill primary" onclick={() => (customs.putBack = [])}>{t.putBack.keep}</button>
      </div>
    {/if}
    {#if updates.available && !updates.dismissed}
      {@render update(updates.available)}
    {/if}
  </div>
</div>

{#snippet update({ version, url }: Update)}
  <div class="toast">
    <p role="status">{t.update.available(version)}</p>
    <button class="pill" onclick={() => (updates.dismissed = true)}>{t.update.later}</button>
    <button class="pill primary" onclick={() => openUpdate(url).catch((e) => (notice = { text: errorMessage(e), failed: true }))}>
      {t.update.download}
    </button>
  </div>
{/snippet}

{#if settings}
  <Settings {customs} {onsaved} ontour={() => (tour = "start")} onclose={() => (settings = false)} />
{/if}
{#if tour}
  <Tour offer={tour === "offer"} onclose={endTour} />
{/if}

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
    grid-template: "header header" 76px "library main" minmax(0, 1fr) / var(--library) minmax(0, 1fr);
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
    background: linear-gradient(
      90deg,
      rgb(10 12 16 / 0.72) 0,
      rgb(10 12 16 / 0.7) calc(var(--library) - 30px),
      rgb(10 12 16 / 0.4) calc(var(--library) + 140px),
      rgb(10 12 16 / 0) calc(var(--library) + 480px)
    );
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
    align-items: center;
    gap: 10px;
    margin-left: auto;
  }

  /* Dans la marge de la partie droite, pour ne pas couvrir la barre de défilement de la liste. */
  .splitter {
    grid-area: main;
    justify-self: start;
    z-index: 1;
    display: grid;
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
  .changes {
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 14px;
  }
  select {
    min-width: 0;
    height: 36px;
    padding: 0 10px;
    border: 1px solid rgb(255 255 255 / 0.45);
    border-radius: 18px;
    background: #1a1d24;
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .toasts {
    position: absolute;
    right: 32px;
    bottom: 24px;
    display: grid;
    justify-items: end;
    gap: 10px;
    max-width: min(760px, calc(100% - 64px));
  }
  .toast {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 16px 14px 20px;
    border: 1px solid #3a404c;
    border-radius: 16px;
    background: #12151b;
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
    font-size: 14px;
  }
  .toast p {
    margin-right: 6px;
    overflow-wrap: anywhere;
  }
  .connect {
    display: grid;
    justify-items: start;
    gap: 14px;
    max-width: 60ch;
    font-size: 14px;
  }
  .notice {
    min-height: 1.45em;
    margin-top: 10px;
    font-size: 14px;
    overflow-wrap: anywhere;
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
