<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import {
    applyImages,
    errorMessage,
    restoreImages,
    saveImages,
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
  import { Family } from "./family.svelte";
  import Gallery from "./Gallery.svelte";
  import Icon from "./Icon.svelte";
  import Library from "./Library.svelte";
  import Media from "./Media.svelte";
  import { readFlag, writeFlag } from "./preferences";
  import { normalize } from "./search";
  import { heroSources } from "./steam-images";
  import SteamImage from "./SteamImage.svelte";
  import Switch from "./Switch.svelte";

  interface Props {
    games: Game[];
    loading: boolean;
    error: string;
    onrefresh: () => void;
    onsettings: () => void;
  }
  interface Notice {
    text: string;
    failed?: boolean;
  }
  let { games, loading, error, onrefresh, onsettings }: Props = $props();

  let query = $state("");
  let picked = $state.raw<Game>();
  /** Change à chaque clic sur un jeu, même déjà affiché : ses images repartent du premier onglet. */
  let visit = $state(0);
  let wide = $state(readFlag("wide_library", true));
  let choices = $state.raw<Record<number, Partial<Record<Slot, GridImage>>>>({});

  let filters = $state<Filters>({
    nsfw_only: readFlag("nsfw_only", false),
    animated: readFlag("animated", true),
  });
  let onlyCovered = $state(readFlag("only_covered", false));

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
      .filter((game) => !onlyCovered || coverage.has(game.app_id));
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
      return "C'est appliqué. Redémarrez Steam si l'image n'y apparaît pas.";
    });

  const save = () =>
    run("save", async () => {
      const folder = await saveImages(selected.name, selection);
      return folder ? `Enregistré dans ${folder}` : undefined;
    });

  const restore = () =>
    run("restore", async () => {
      const id = selected.app_id;
      await restoreImages(id);
      choices = { ...choices, [id]: {} };
      await customs.load();
      return "Les images d'avant sont rétablies. Redémarrez Steam si elles n'y apparaissent pas.";
    });

  const hint = $derived(selection.length ? undefined : "Choisissez d'abord une image ci-dessous");

  const checkCoverage = () =>
    coverage.check(
      listed.map((game) => game.app_id),
      $state.snapshot(filters),
    );

  $effect(() => {
    writeFlag("nsfw_only", filters.nsfw_only);
    writeFlag("animated", filters.animated);
    writeFlag("only_covered", onlyCovered);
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

  function resize(value: boolean) {
    wide = value;
    writeFlag("wide_library", value);
  }

  function choose(slot: Slot, image: GridImage | undefined) {
    choices = { ...choices, [selected.app_id]: { ...chosen, [slot]: image } };
    notice = undefined;
  }
</script>

<div class={["showcase", { wide }]}>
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
      <input type="search" bind:value={query} placeholder="Rechercher un jeu" aria-label="Rechercher un jeu" />
    </label>
    <div class="tabs" role="group" aria-label="Bibliothèque">
      <button aria-pressed={source === "mine"} onclick={() => show("mine")}>Mes jeux</button>
      <button aria-pressed={source === "family"} onclick={() => show("family")}>Famille</button>
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="actions">
      <button class="pill" onclick={refresh} disabled={loading}>{loading ? "Actualisation…" : "Actualiser"}</button>
      <button class="pill" onclick={onsettings}>Réglages</button>
    </div>
  </header>

  <Library
    title={source === "mine" ? "Mes jeux" : "Famille"}
    games={visible}
    {selected}
    {wide}
    customCover={(game) => customs.url(game.app_id, "portrait")}
    onlogout={source === "family" && family.games && !family.busy ? () => family.logOut() : undefined}
    onselect={select}
    onresize={resize}
  >
    {#snippet controls()}
      <Switch bind:checked={onlyCovered} label="Avec images SteamGridDB" />
      {#if coverage.error}
        <span role="alert">{coverage.error}</span>
        <button class="pill" onclick={checkCoverage}>Réessayer</button>
      {:else if coverage.remaining}
        <span role="status">Encore {coverage.remaining} à vérifier…</span>
      {/if}
    {/snippet}
    {#snippet empty()}
      {#if source === "mine" || family.games}
        <p>
          {listed.length
            ? coverage.remaining
              ? "Recherche des jeux qui ont des images…"
              : "Aucun jeu trouvé"
            : source === "mine"
              ? "Ce compte ne possède aucun jeu."
              : "Votre famille ne partage aucun autre jeu."}
        </p>
      {:else if family.busy}
        <p role="status">Chargement de la famille…</p>
      {:else}
        <div class="connect">
          {#if family.error}<p role="alert">{family.error}</p>{/if}
          <p>
            Connectez-vous à Steam pour voir les jeux que votre famille partage. La connexion se fait sur
            le site de Steam et reste sur cet ordinateur.
          </p>
          <button class="pill primary" onclick={() => family.load(true)}>Se connecter à Steam</button>
        </div>
      {/if}
    {/snippet}
  </Library>

  {#if selected}
    <main>
      <div class="title">
        <div class="chosen">
          {#if chosen.portrait}
            {#key chosen.portrait.id}<Media src={chosen.portrait.url} alt="Grid choisie" />{/key}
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
          <div class="row">
            <button class="pill primary" disabled={!selection.length || !!working} title={hint} onclick={apply}>
              <Icon name="check" />{working === "apply" ? "Application…" : "Appliquer dans Steam"}
            </button>
            <button class="pill" disabled={!selection.length || !!working} title={hint} onclick={save}>
              <Icon name="download" />{working === "save" ? "Enregistrement…" : "Télécharger"}
            </button>
            {#if customs.restorable(selected.app_id)}
              <button class="pill" disabled={!!working} onclick={restore}>
                <Icon name="undo" />{working === "restore" ? "Retour…" : "Rétablir"}
              </button>
            {/if}
          </div>
          <p class="notice" role={notice?.failed ? "alert" : "status"}>{notice?.text ?? ""}</p>
        </div>
      </div>
      {#key `${selected.app_id} ${visit}`}
        <Gallery game={selected} bind:filters {chosen} onchoose={choose} {onsettings} />
      {/key}
    </main>
  {/if}
</div>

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
    grid-template: "header header" 76px "library main" minmax(0, 1fr) / clamp(340px, 38.4vw, 552px) minmax(0, 1fr);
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
    background: linear-gradient(90deg, rgb(10 12 16 / 0.72) 0, rgb(10 12 16 / 0.7) 36%, rgb(10 12 16 / 0.4) 48%, rgb(10 12 16 / 0) 72%);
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
    gap: 10px;
    margin-left: auto;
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
