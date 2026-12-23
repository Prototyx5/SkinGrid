<script lang="ts">
  import type { Game } from "./api";
  import Cover from "./Cover.svelte";
  import { normalize } from "./search";

  interface Props {
    games: Game[];
    loading: boolean;
    error: string;
    onrefresh: () => void;
    onsettings: () => void;
    onselect: (game: Game) => void;
  }
  let { games, loading, error, onrefresh, onsettings, onselect }: Props = $props();

  let query = $state("");
  const indexed = $derived(games.map((game) => ({ game, key: normalize(game.name) })));
  const visible = $derived.by(() => {
    const words = normalize(query).split(" ");
    return indexed.filter(({ key }) => words.every((word) => key.includes(word)));
  });

  const count = new Intl.NumberFormat("fr-FR");
  const playtime = (minutes: number) =>
    minutes === 0
      ? "Jamais lancé"
      : minutes < 60
        ? `${minutes} min`
        : `${count.format(Math.round(minutes / 60))} h`;
</script>

<header>
  <h1>Bibliothèque</h1>
  <input type="search" bind:value={query} placeholder="Rechercher un jeu" aria-label="Rechercher un jeu" />
  <span role="status">{count.format(visible.length)} {visible.length > 1 ? "jeux" : "jeu"}</span>
  <button onclick={onrefresh} disabled={loading}>{loading ? "Actualisation…" : "Actualiser"}</button>
  <button onclick={onsettings}>Réglages</button>
</header>

{#if error}<p class="banner" role="alert">{error}</p>{/if}

<main class="grid">
  {#each visible as { game } (game.app_id)}
    <button class="game" title={game.name} onclick={() => onselect(game)}>
      <Cover appId={game.app_id} name={game.name} />
      <strong>{game.name}</strong>
      <span>{playtime(game.playtime_minutes)}</span>
    </button>
  {:else}
    <p class="empty">
      {games.length ? `Aucun jeu ne correspond à « ${query} ».` : "Ce compte ne possède aucun jeu."}
    </p>
  {/each}
</main>
