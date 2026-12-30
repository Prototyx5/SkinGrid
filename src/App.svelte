<script lang="ts">
  import { onMount } from "svelte";
  import { errorMessage, getPreferences, getSetup, listGames, setLanguage, type Game, type Setup } from "./lib/api";
  import { i18n, type Language } from "./lib/i18n/index.svelte";
  import Icon from "./lib/Icon.svelte";
  import QuitDialog from "./lib/QuitDialog.svelte";
  import LanguageChoice from "./lib/LanguageChoice.svelte";
  import SetupScreen from "./lib/SetupScreen.svelte";
  import Showcase from "./lib/Showcase.svelte";
  import { unsaved } from "./lib/unsaved.svelte";
  import { updates } from "./lib/updates.svelte";

  let setup = $state<Setup>();
  let games = $state.raw<Game[]>();
  /** Change quand le compte change : la vitrine repart alors de zéro. */
  let connection = $state(0);
  let asking = $state<"language" | "connection">();
  let loading = $state(true);
  let error = $state("");

  async function load() {
    loading = true;
    error = "";
    try {
      setup = await getSetup();
      if (setup.steam_id && setup.has_steam_key) games = await listGames();
      else asking = "connection";
    } catch (e) {
      error = errorMessage(e);
    } finally {
      loading = false;
    }
  }

  async function start() {
    // Sans attendre la réponse : un échec ne se voit que dans les réglages.
    updates.check();
    const { language } = await getPreferences();
    if (!language) {
      asking = "language";
      return;
    }
    i18n.language = language;
    await load();
  }

  async function chooseLanguage(language: Language) {
    i18n.language = language;
    asking = undefined;
    // Si l'enregistrement échoue, la question reviendra au prochain lancement.
    await setLanguage(language).catch(console.error);
    await load();
  }

  async function connect() {
    try {
      setup = await getSetup();
      asking = "connection";
    } catch (e) {
      error = errorMessage(e);
    }
  }

  function saved(result: Game[], newAccount = true) {
    games = result;
    error = "";
    asking = undefined;
    if (newAccount) connection++;
  }

  onMount(start);
  unsaved.watch();
</script>

{#if unsaved.asking}<QuitDialog />{/if}
{#if asking === "language"}
  <LanguageChoice onchoose={chooseLanguage} />
{:else if asking === "connection" && setup}
  <SetupScreen {setup} onsaved={saved} onback={() => (asking = error ? undefined : "language")} />
{:else if games}
  {#key connection}
    <Showcase {games} {loading} {error} onrefresh={load} onsaved={saved} />
  {/key}
{:else}
  <main class="center">
    {#if loading}
      <Icon name="spinner" />
      <p role="status">{i18n.t.loadingLibrary}</p>
    {:else}
      <p role="alert">{error}</p>
      <div class="row">
        <button class="pill primary" onclick={load}><Icon name="refresh" />{i18n.t.retry}</button>
        <button class="pill" onclick={connect}><Icon name="user" />{i18n.t.preferences.connection}</button>
      </div>
    {/if}
  </main>
{/if}
