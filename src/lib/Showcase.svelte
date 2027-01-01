<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import {
    applyImages,
    errorMessage,
    fullImage,
    isImported,
    restoreImages,
    saveImages,
    SLOTS,
    type Choice,
    type Filters,
    type Game,
    type GridImage,
    type Slot,
  } from "./api";
  import Brand from "./Brand.svelte";
  import Cover from "./Cover.svelte";
  import { Coverage } from "./coverage.svelte";
  import { Customs } from "./customs.svelte";
  import EmptyState from "./EmptyState.svelte";
  import { Family } from "./family.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import Library from "./Library.svelte";
  import LinkedText from "./LinkedText.svelte";
  import Media from "./Media.svelte";
  import Morph from "./Morph.svelte";
  import RestartSteam from "./RestartSteam.svelte";
  import RemoveMenu from "./RemoveMenu.svelte";
  import GameFilterBar from "./GameFilterBar.svelte";
  import { GameFilters } from "./game-filters.svelte";
  import { readFlag, readNumber, writeFlag, writeNumber } from "./preferences";
  import { normalize } from "./search";
  import Settings from "./Settings.svelte";
  import { heroSources } from "./steam-images";
  import Splitter from "./Splitter.svelte";
  import { steam } from "./steam.svelte";
  import SteamImage from "./SteamImage.svelte";
  import Swap from "./Swap.svelte";
  import Tour from "./Tour.svelte";
  import { unsaved } from "./unsaved.svelte";
  import UpdateNotice from "./UpdateNotice.svelte";
  import { updates } from "./updates.svelte";

  interface Props {
    games: Game[];
    loading: boolean;
    error: string;
    onrefresh: () => void;
    /** Le compte ou les clés ont changé dans les réglages. */
    onsaved: (games: Game[], newAccount: boolean) => void;
  }
  interface Notice {
    text: string;
    failed?: boolean;
  }
  let { games, loading, error, onrefresh, onsaved }: Props = $props();

  const t = $derived(i18n.t);

  let query = $state("");
  /** Jeu ouvert dans chaque liste : changer de liste ne montre pas un jeu de l'autre. */
  let picked = $state.raw<{ mine?: Game; family?: Game }>({});
  /** Change à chaque clic sur un jeu, même déjà affiché : ses images repartent du premier onglet. */
  let visit = $state(0);
  /** Type d'image à montrer d'abord. Sans choix, le premier qui a des images. */
  let slot = $state<Slot>();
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

  /** La partie de droite est étroite : les boutons secondaires n'y gardent que leur icône. */
  const compact = $derived(windowWidth - (wide ? libraryWidth : 0) < 700);

  function resizeLibrary(value?: number) {
    chosenWidth = value;
    writeNumber("library_width", value);
  }

  type Images = Partial<Record<Slot, GridImage>>;
  /** Images choisies pour chaque jeu, pas encore dans Steam. */
  let choices = $state.raw<Record<number, Images>>({});
  /** Images que l'app a posées dans Steam depuis son ouverture. */
  let applied = $state.raw<Record<number, Images>>({});

  let filters = $state<Filters>({
    nsfw_only: readFlag("nsfw_only", false),
    animated: readFlag("animated", true),
  });
  const gameFilters = new GameFilters();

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
  /** Dit si les filtres de la liste gardent ce jeu. `undefined` tant qu'on ne le sait pas encore. */
  function kept({ app_id }: Game) {
    if (gameFilters.onlyCovered && !coverage.has(app_id)) return coverage.knows(app_id) ? false : undefined;
    if (!gameFilters.byImage) return true;
    return customs.loaded ? gameFilters.matches((slot) => customs.has(app_id, slot)) : undefined;
  }
  /** Jeux dont le nom correspond à la recherche, avant les filtres. */
  const named = $derived.by(() => {
    const words = normalize(query).split(" ");
    return indexed.filter(({ key }) => words.every((word) => key.includes(word))).map(({ game }) => game);
  });
  const visible = $derived(named.filter(kept));
  /** Premier jeu de la liste, sans la recherche : il ne change pas à chaque lettre tapée. */
  const first = $derived.by(() => {
    const game = listed.find((game) => kept(game) !== false);
    return game && kept(game) ? game : undefined;
  });
  /** La famille n'est pas connectée : il n'y a ni liste ni jeu à montrer. */
  const invited = $derived(source === "family" && !family.games);
  /** Absent quand la liste n'a aucun jeu : la partie de droite, et donc ses actions, ne s'affichent pas. */
  const selected = $derived((picked[source] ?? first) as Game);
  /** Un filtre a changé : le jeu affiché dans cette liste peut ne plus y être. */
  let review = $state.raw({ mine: false, family: false });
  let shown: Game | undefined;
  const chosen = $derived(choices[selected?.app_id] ?? {});

  const chosenSlots = $derived(SLOTS.filter((slot) => chosen[slot]));
  /** Image posée par l'app, si elle est toujours dans Steam. */
  const inSteam = (slot: Slot) =>
    customs.has(selected.app_id, slot) ? applied[selected.app_id]?.[slot] : undefined;

  const customHero = $derived(selected && customs.url(selected.app_id, "hero"));
  const listChoices = (find: (slot: Slot) => GridImage | undefined): Choice[] =>
    SLOTS.flatMap((slot) => {
      const image = find(slot);
      return image ? [{ slot, url: image.url, id: isImported(image) ? undefined : image.id, nsfw: image.nsfw }] : [];
    });
  const selection = $derived(listChoices((slot) => chosen[slot]));
  /** Une image déjà appliquée peut encore être téléchargée. */
  const savable = $derived(selected ? listChoices((slot) => chosen[slot] ?? inSteam(slot)) : []);

  function show(value: "mine" | "family") {
    if (value === "family" && !family.games) family.load();
    if (source === value) return;
    source = value;
    slot = undefined;
    notice = undefined;
    done = false;
  }

  /** Garde ce jeu affiché, même si ce que la personne en fait le retire de la liste filtrée. */
  function pin(game = selected) {
    picked = { ...picked, [source]: game };
    review = { ...review, [source]: false };
  }

  function select(game: Game, wanted?: Slot) {
    pin(game);
    slot = wanted;
    visit++;
    notice = undefined;
    done = false;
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
    if (game === selected?.app_id) notice = result;
  }

  /** L'image vient d'être appliquée et rien d'autre n'a été choisi depuis. */
  let done = $state(false);

  const apply = () =>
    run("apply", async () => {
      const id = selected.app_id;
      const images: Images = Object.fromEntries(Object.entries(chosen).filter(([, image]) => image));
      await applyImages(id, selection);
      steam.changed();
      applied = { ...applied, [id]: { ...applied[id], ...images } };
      // Avant d'oublier le choix : sans cela, la marque « Choisie » disparaît un instant au lieu de changer.
      try {
        await customs.load();
      } finally {
        // Une autre image a pu être choisie pendant l'envoi : elle reste à appliquer.
        const later = Object.entries(choices[id] ?? {}).filter(([slot, image]) => image && image !== images[slot as Slot]);
        choices = { ...choices, [id]: Object.fromEntries(later) };
        done = id === selected?.app_id && !later.length;
      }
      return done ? t.game.applied : undefined;
    });

  /** Applique les images choisies pour tous les jeux, avant un redémarrage de l'app. */
  async function applyAll() {
    try {
      for (const [id, images] of Object.entries(choices)) {
        const list = listChoices((slot) => images[slot]);
        if (!list.length) continue;
        await applyImages(Number(id), list);
        steam.changed();
        applied = { ...applied, [id]: { ...applied[Number(id)], ...images } };
        choices = { ...choices, [id]: {} };
      }
    } catch (e) {
      notice = { text: errorMessage(e), failed: true };
      throw e;
    } finally {
      await customs.load();
    }
  }

  const save = () =>
    run("save", async () => {
      const folder = await saveImages(selected.name, savable);
      return folder ? t.game.downloaded(folder) : undefined;
    });

  const restore = () =>
    run("restore", async () => {
      const id = selected.app_id;
      await restoreImages(id);
      steam.changed();
      choices = { ...choices, [id]: {} };
      applied = { ...applied, [id]: {} };
      done = false;
      await customs.load();
      return t.game.restored;
    });

  const applyState = $derived(
    working === "apply" ? "busy" : selection.length ? "ready" : done ? "done" : "empty",
  );

  async function remove(slots: Slot[]) {
    pin();
    notice = undefined;
    done = false;
    await customs.remove(selected.app_id, selected.name, slots);
  }

  const searching = $derived(query.trim() !== "");
  /** « Avec images SteamGridDB » cacherait tous les jeux, même sans aucun autre filtre. */
  const noneCovered = $derived(gameFilters.onlyCovered && !listed.some((game) => coverage.has(game.app_id)));
  /** SteamGridDB n'a pas répondu : des jeux qui ont peut-être des images manquent à la liste. */
  const unchecked = $derived(
    !!coverage.error &&
      named.some(({ app_id }) => !gameFilters.byImage || gameFilters.matches((slot) => customs.has(app_id, slot))),
  );
  /**
   * « Avec images SteamGridDB » reste mis s'il laisse des jeux à montrer : le retirer montrerait aussi
   * ceux sans image à proposer, comme ceux qui n'ont que du NSFW.
   */
  function clearFilters() {
    if (noneCovered) gameFilters.onlyCovered = false;
    query = "";
    gameFilters.setGames("all");
  }

  let searchField: HTMLInputElement;
  /** Ctrl+F mène à la recherche de jeux plutôt qu'à celle du navigateur intégré. */
  function shortcut(event: KeyboardEvent) {
    if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "f") return;
    event.preventDefault();
    if (!document.querySelector("dialog[open]")) searchField.select();
  }

  const checkCoverage = () =>
    coverage.check(
      listed.map((game) => game.app_id),
      $state.snapshot(filters),
    );

  $effect(() => {
    writeFlag("nsfw_only", filters.nsfw_only);
    writeFlag("animated", filters.animated);
    gameFilters.save();
  });

  // Le jeu affiché reste le même quand un filtre change, sauf si ce filtre le cache.
  $effect.pre(() => {
    void [gameFilters.games, gameFilters.slots, gameFilters.onlyCovered && [filters.nsfw_only, filters.animated]];
    untrack(() => {
      if (!shown) return;
      picked = { ...picked, [source]: shown };
      review = { mine: true, family: true };
    });
  });

  $effect(() => {
    // Dépend du filtre, des jeux listés et des filtres d'images.
    if (gameFilters.onlyCovered) {
      const ids = listed.map((game) => game.app_id);
      const wanted = $state.snapshot(filters);
      untrack(() => coverage.check(ids, wanted));
    } else untrack(() => coverage.stop());
  });

  // Après la vérification ci-dessus, qui met à jour ce que l'on sait de chaque jeu.
  $effect(() => {
    const game = picked[source];
    if (!game || !review[source]) return;
    const keep = Object.values(choices[game.app_id] ?? {}).some(Boolean) || kept(game);
    if (keep === undefined) return;
    review = { ...review, [source]: false };
    if (!keep) {
      picked = { ...picked, [source]: undefined };
      slot = undefined;
      notice = undefined;
      done = false;
    }
  });
  $effect(() => void (shown = selected));

  onMount(() => customs.load());

  const names = $derived(new Map([...games, ...(family.games ?? [])].map((game) => [game.app_id, game.name])));

  $effect(() => {
    const waiting = Object.entries(choices)
      .map(([id, images]) => ({ id: Number(id), count: Object.values(images).filter(Boolean).length }))
      .filter(({ count }) => count);
    unsaved.images = {
      count: waiting.reduce((total, { count }) => total + count, 0),
      games: waiting.map(({ id }) => names.get(id)).filter((name) => name !== undefined),
    };
    return () => (unsaved.images = { count: 0, games: [] });
  });

  function gameNames(ids: number[]) {
    const known = [...new Set(ids.map((id) => names.get(id)))].filter((name) => name !== undefined);
    return known.length > 4 ? [...known.slice(0, 4), "…"] : known;
  }

  function endTour() {
    tour = undefined;
    writeFlag("tour_seen", true);
  }

  function resize(value: boolean) {
    wide = value;
    writeFlag("wide_library", value);
  }

  function choose(slot: Slot, image: GridImage | undefined) {
    pin();
    choices = { ...choices, [selected.app_id]: { ...chosen, [slot]: image } };
    notice = undefined;
    done = false;
  }
</script>

<svelte:window bind:innerWidth={windowWidth} onkeydown={shortcut} />

<div class={["showcase", { wide, compact }]} style:--library="{libraryWidth}px">
  <div class="backdrop" aria-hidden="true">
    {#if selected && !invited}
      {#key `${selected.app_id} ${chosen.hero?.url ?? customHero}`}
        <div transition:fade={{ duration: 200 }}>
          {#if chosen.hero}
            <img src={fullImage(chosen.hero)} alt="" />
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
      <input type="search" bind:this={searchField} bind:value={query} placeholder={t.header.search} aria-label={t.header.search} />
    </label>
    <div class="tabs" role="group" aria-label={t.header.library} data-tour="source">
      <button aria-pressed={source === "mine"} onclick={() => show("mine")}>{t.header.mine}</button>
      <button aria-pressed={source === "family"} onclick={() => show("family")}>{t.header.family}</button>
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="pill" onclick={refresh} disabled={loading} aria-busy={loading}>
        <Icon name={loading ? "spinner" : "refresh"} /><Morph text={loading ? t.header.refreshing : t.header.refresh} hold={loading} />
      </button>
      <button class="pill" data-tour="settings" onclick={() => (settings = true)}>
        <Icon name="settings" />{t.settings}
      </button>
    </div>
  </header>

  {#if invited}
    <main class="connect">
      <h2>{t.family.title}</h2>
      {#if family.busy}
        <p role="status"><Icon name="spinner" />{t.family.loading}</p>
      {:else}
        {#if family.error}<p role="alert">{family.error}</p>{/if}
        <p>{t.family.invite}</p>
        <button class="pill primary" onclick={() => family.load(true)}><Icon name="user" />{t.family.logIn}</button>
      {/if}
    </main>
  {:else}
  <Library
    title={source === "mine" ? t.header.mine : t.header.family}
    filtered={gameFilters.active}
    games={visible}
    {selected}
    {wide}
    pending={(game) => Object.values(choices[game.app_id] ?? {}).some(Boolean)}
    customCover={(game) => customs.url(game.app_id, "portrait")}
    onlogout={source === "family" && !family.busy ? () => family.logOut() : undefined}
    onselect={select}
    onresize={resize}
  >
    {#snippet controls()}
      <GameFilterBar filters={gameFilters} />
      {#if gameFilters.byImage && customs.error}<span role="alert">{customs.error}</span>{/if}
      <!-- Quand la liste est vide à cause de cela, c'est elle qui le dit. -->
      {#if coverage.error && (visible.length || !unchecked)}
        <span role="alert">{coverage.error}</span>
        <button class="pill" onclick={checkCoverage}><Icon name="refresh" />{t.retry}</button>
      {:else if coverage.remaining}
        <span class="to-check" role="status"><Morph text={t.library.toCheck(i18n.number(coverage.remaining))} wait /></span>
      {/if}
    {/snippet}
    {#snippet empty()}
      {#if !listed.length}
        <EmptyState
          title={source === "mine" ? t.library.noGames : t.library.noFamilyGames}
          hint={family.error}
          failed
        />
      {:else if coverage.remaining || !customs.loaded}
        <p class="searching" role="status"><Icon name="spinner" />{t.library.searching}</p>
      {:else if unchecked}
        <EmptyState title={t.library.unchecked} hint={coverage.error} failed>
          <button class="pill" onclick={checkCoverage}><Icon name="refresh" />{t.retry}</button>
        </EmptyState>
      {:else}
        <EmptyState
          title={t.library.noMatch}
          hint={searching
            ? gameFilters.active
              ? t.library.checkBoth
              : t.library.checkSearch
            : noneCovered
              ? t.library.noneCovered
              : t.checkFilters}
        >
          <button class="pill" onclick={clearFilters}><Icon name="close" />{t.showAll}</button>
        </EmptyState>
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
  {/if}

  {#if selected && !invited}
    <main>
      <div class="title">
        <div class="chosen">
          {#if chosen.portrait}
            {#key chosen.portrait.id}<Media src={fullImage(chosen.portrait)} alt={t.game.chosenGrid} />{/key}
          {:else}
            <Cover
              appId={selected.app_id}
              name={selected.name}
              custom={customs.url(selected.app_id, "portrait")}
            />
          {/if}
          {#if chosen.portrait}<span class="preview">{t.game.preview}</span>{/if}
        </div>
        <div class="text">
          <h1 title={selected.name}>{selected.name}</h1>
          <div class="row" data-tour="actions">
            <!-- Le même bouton passe par tous les états : le focus du clavier ne se perd pas. -->
            <button
              class={["pill", "apply", applyState === "done" ? "done" : "primary"]}
              disabled={applyState === "empty" || (!!working && working !== "apply")}
              aria-disabled={applyState !== "ready"}
              aria-busy={applyState === "busy"}
              aria-describedby="game-status"
              onclick={() => applyState === "ready" && !working && apply()}
            >
              <Swap
                id={String(applyState === "done")}
                color={applyState === "done" ? "var(--done)" : applyState === "empty" ? undefined : "var(--bg)"}
              >
                <Icon name={applyState === "busy" ? "spinner" : applyState === "done" ? "check" : "apply"} />
                <Morph
                  text={applyState === "busy" ? t.game.applying : applyState === "done" ? t.game.inSteam : t.game.apply(selection.length)}
                  hold={applyState === "busy"}
                />
              </Swap>
            </button>
            <button
              class="pill"
              disabled={!savable.length || !!working}
              aria-busy={working === "save"}
              aria-describedby="game-status"
              title={compact ? t.game.download : undefined}
              onclick={save}
            >
              <Icon name={working === "save" ? "spinner" : "download"} /><span class="optional"
                ><Morph text={working === "save" ? t.game.downloading : t.game.download} hold={working === "save"} /></span
              >
            </button>
            {#if customs.changed(selected.app_id)}
              <RemoveMenu
                {compact}
                slots={customs.slots(selected.app_id)}
                busy={working === "restore" || customs.removing}
                disabled={!!working || customs.removing}
                onremove={remove}
                onrestore={customs.hadPrevious(selected.app_id) ? restore : undefined}
              />
            {/if}
          </div>
          <div class="status">
            <p class="notice" id="game-status" role={notice?.failed ? "alert" : "status"}>
              <!-- Les lettres ne bougent que si la même phrase s'allonge ou raccourcit. -->
              <Swap id={notice?.text ?? (chosenSlots.length ? "pending" : done ? t.game.applied : "")} lines>
                {#if notice}
                  <Icon name={notice.failed ? "warning" : "check"} /><span><LinkedText text={notice.text} /></span>
                {:else if chosenSlots.length}
                  <Icon name="clock" /><Morph text={t.game.pending(chosenSlots.map((slot) => t.slots[slot]))} lines />
                {:else if done}
                  <Icon name="check" /><span>{t.game.applied}</span>
                {:else}
                  <span>{t.game.chooseFirst}</span>
                {/if}
              </Swap>
            </p>
            <RestartSteam />
          </div>
        </div>
      </div>
      {#key `${selected.app_id} ${visit}`}
        <Gallery
          game={selected}
          start={slot}
          bind:filters
          {chosen}
          current={(slot) => customs.url(selected.app_id, slot)}
          applied={(slot) => inSteam(slot)?.id ?? customs.imageId(selected.app_id, slot)}
          removing={customs.removing}
          onremove={(slot) => remove([slot])}
          onchoose={choose}
          onsettings={() => (settings = true)}
        />
      {/key}
    </main>
  {/if}

  <div class="toasts" aria-live="polite">
    {#if customs.removalError}
      <div class="toast">
        <p role="alert">{customs.removalError}</p>
        <button class="pill" onclick={() => (customs.removalError = "")}><Icon name="close" />{t.close}</button>
      </div>
    {/if}
    {#if customs.removal}
      <div class="toast">
        <p>{t.removal.message(customs.removal)}</p>
        {#if customs.removal.removed}
          <button class="pill primary" disabled={customs.removing} onclick={customs.undoRemoval}>
            <Icon name="undo" />{t.removal.undo}
          </button>
        {/if}
        <button class="pill icon" aria-label={t.close} title={t.close} onclick={() => (customs.removal = undefined)}>
          <Icon name="close" />
        </button>
      </div>
    {/if}
    {#if customs.keepError}
      <div class="toast">
        <p role="alert">{t.putBack.failed(customs.keepError)}</p>
        <button class="pill" onclick={() => (customs.keepError = "")}><Icon name="close" />{t.close}</button>
      </div>
    {/if}
    {#if customs.putBack.length}
      <div class="toast">
        <p role="status">{t.putBack.message(customs.putBack.length, gameNames(customs.putBack.map((place) => place.app_id)))}</p>
        <button class="pill" onclick={() => customs.takeOff()}><Icon name="trash" />{t.putBack.remove}</button>
        <button class="pill primary" onclick={() => (customs.putBack = [])}><Icon name="check" />{t.putBack.keep}</button>
      </div>
    {/if}
    {#if customs.lostIcons.length}
      <div class="toast">
        <p role="status">{t.lostIcons.message(customs.lostIcons.length, gameNames(customs.lostIcons))}</p>
        <button class="pill" onclick={() => customs.answerLostIcons(false)}><Icon name="close" />{t.lostIcons.leave}</button>
        <button class="pill primary" onclick={() => customs.answerLostIcons(true)}><Icon name="undo" />{t.lostIcons.putBack(customs.lostIcons.length)}</button>
      </div>
    {/if}
    {#if updates.installed}
      <div class="toast">
        <span class="installed"><Icon name="check" /></span>
        <p role="status">{t.update.installed(updates.version)}</p>
        <button class="pill icon" aria-label={t.close} title={t.close} onclick={() => (updates.installed = false)}>
          <Icon name="close" />
        </button>
      </div>
    {/if}
    {#if updates.shown}<UpdateNotice onapply={applyAll} />{/if}
  </div>
</div>

{#if settings}
  <Settings
    {customs}
    {games}
    familyGames={family.games && familyGames}
    onapply={applyAll}
    onsaved={(result, newAccount) => {
      onsaved(result, newAccount);
      // Une nouvelle clé peut débloquer la liste d'images affichée derrière.
      visit++;
    }}
    onopen={(game, slot) => {
      show(owned.has(game.app_id) ? "mine" : "family");
      select(game, slot);
    }}
    ontour={() => {
      show("mine");
      tour = "start";
    }}
    onclose={() => (settings = false)}
  />
{/if}
{#if tour}
  <Tour offer={tour === "offer"} onclose={endTour} />
{/if}

<style>
  .showcase {
    --stage: 52vh;
    /* Rien ne sépare la liste du jeu ouvert, sauf cet espace : la bannière passe derrière les deux. */
    --gap: 64px;
    position: relative;
    height: 100vh;
    display: grid;
    grid-template: "header" 76px "strip" 158px "main" minmax(0, 1fr) / minmax(0, 1fr);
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

  .compact {
    --gap: 40px;
  }
  /* Fenêtre basse : le jeu ouvert laisse plus de place aux images. */
  @media (max-height: 760px) {
    .showcase {
      --stage: 266px;
    }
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
    outline-offset: -2px;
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

  /* Au milieu de l'espace. */
  .splitter {
    margin-left: calc(var(--gap) / 2 - 8px);
    grid-area: main;
    justify-self: start;
    z-index: 1;
    display: grid;
  }
  header {
    z-index: 3;
  }
  main {
    grid-area: main;
    min-height: 0;
    display: flex;
    flex-direction: column;
    /* Les images laissent déjà 8 px à leur contour. */
    padding-left: calc(var(--gap) - 8px);
  }
  .showcase:not(.wide) main:not(.connect) {
    padding-left: 24px;
  }
  .title {
    /* Le menu « Retirer » passe au-dessus des images proposées. */
    position: relative;
    z-index: 2;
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
    position: relative;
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
  .preview {
    position: absolute;
    inset: auto 0 0;
    padding: 4px;
    background: var(--accent);
    color: var(--bg);
    font-size: 12px;
    font-weight: 600;
    text-align: center;
  }
  .apply {
    transition:
      background-color 0.25s,
      border-color 0.25s;
  }
  .done {
    border-color: var(--done);
    color: var(--done);
  }
  .searching {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: auto;
  }
  /* Posé sur le bas de la liste : les jeux ne descendent pas pendant la recherche. */
  .to-check {
    position: absolute;
    z-index: 1;
    inset: auto 0 16px;
    width: fit-content;
    margin: auto;
    padding: 7px 14px;
    border: 1px solid #3a404c;
    border-radius: 18px;
    background: var(--panel);
  }
  .toasts {
    z-index: 4;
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
    background: var(--panel);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
    font-size: 14px;
  }
  .installed {
    display: flex;
    color: var(--done);
  }
  .toast p {
    margin-right: 6px;
    overflow-wrap: anywhere;
  }
  /* Sans la famille, il n'y a ni liste ni jeu à montrer : l'invitation prend leur place. */
  .connect {
    grid-column: 1 / -1;
    grid-row: 2 / -1;
    align-self: center;
    justify-self: center;
    display: grid;
    justify-items: center;
    gap: 20px;
    max-width: 62ch;
    padding: 0 32px 76px;
    text-align: center;
    text-wrap: balance;
  }
  .connect h2 {
    font-size: 32px;
    letter-spacing: -0.02em;
  }
  .connect p {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .notice {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    font-size: 14px;
    overflow-wrap: anywhere;
  }
  /* Hauteur du bouton de redémarrage : les images ne bougent pas quand il apparaît. */
  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    min-height: 36px;
    margin-top: 8px;
    font-size: 14px;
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
