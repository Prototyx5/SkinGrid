<script lang="ts">
  import { onMount } from "svelte";
  import { errorMessage, getSetup, listGames, type Game, type Setup } from "./lib/api";
  import SetupForm from "./lib/SetupForm.svelte";
  import Showcase from "./lib/Showcase.svelte";

  let setup = $state<Setup>();
  let games = $state.raw<Game[]>();
  let editing = $state(false);
  let loading = $state(true);
  let error = $state("");

  async function load() {
    loading = true;
    error = "";
    try {
      setup = await getSetup();
      if (setup.steam_id && setup.has_steam_key) games = await listGames();
      else editing = true;
    } catch (e) {
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  async function openSettings() {
    try {
      setup = await getSetup();
      editing = true;
    } catch (e) {
      error = errorMessage(e);
    }
  }

  function saved(result: Game[]) {
    games = result;
    error = "";
    editing = false;
  }

  onMount(load);
</script>

{#if editing && setup}
  <SetupForm {setup} onsaved={saved} oncancel={games ? () => (editing = false) : undefined} />
{:else if games}
  <Showcase {games} {loading} {error} onrefresh={load} onsettings={openSettings} />
{:else}
  <main class="center">
    {#if loading}
      <p role="status">Chargement de votre bibliothèque…</p>
    {:else}
      <p role="alert">{error}</p>
      <div class="row">
        <button class="pill primary" onclick={load}>Réessayer</button>
        <button class="pill" onclick={openSettings}>Réglages</button>
      </div>
    {/if}
  </main>
{/if}
