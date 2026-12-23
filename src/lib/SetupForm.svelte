<script lang="ts">
  import { untrack } from "svelte";
  import Brand from "./Brand.svelte";
  import { errorMessage, saveSetup, type Game, type Setup } from "./api";

  interface Props {
    setup: Setup;
    onsaved: (games: Game[]) => void;
    oncancel?: () => void;
  }
  let { setup, onsaved, oncancel }: Props = $props();

  let profile = $state(untrack(() => setup.steam_id ?? setup.accounts[0]?.steam_id ?? ""));
  let steamKey = $state("");
  let steamgriddbKey = $state("");
  let saving = $state(false);
  let error = $state("");

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = "";
    try {
      onsaved(await saveSetup(profile, steamKey, steamgriddbKey));
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }
</script>

<main class="center">
  <form onsubmit={submit}>
    <Brand />
    <h1>Connecter votre bibliothèque</h1>

    {#if setup.accounts.length}
      <fieldset>
        <legend>Comptes trouvés sur cet ordinateur</legend>
        <div class="row">
          {#each setup.accounts as account (account.steam_id)}
            <button
              class="pill"
              type="button"
              aria-pressed={profile === account.steam_id}
              onclick={() => (profile = account.steam_id)}>{account.name}</button
            >
          {/each}
        </div>
      </fieldset>
    {/if}

    <label>
      Compte Steam
      <input bind:value={profile} required spellcheck="false" placeholder="Adresse du profil ou SteamID64" />
    </label>

    <label>
      Clé Steam
      <input
        type="password"
        bind:value={steamKey}
        required={!setup.has_steam_key}
        autocomplete="off"
        placeholder={setup.has_steam_key ? "Déjà enregistrée" : ""}
      />
      <small>À créer sur steamcommunity.com/dev/apikey</small>
    </label>

    <label>
      Clé SteamGridDB
      <input
        type="password"
        bind:value={steamgriddbKey}
        autocomplete="off"
        placeholder={setup.has_steamgriddb_key ? "Déjà enregistrée" : ""}
      />
      <small>À créer sur steamgriddb.com, dans Préférences puis API. Elle est nécessaire pour choisir des images.</small>
    </label>

    {#if error}<p role="alert">{error}</p>{/if}

    <div class="row">
      <button class="pill primary" disabled={saving}>{saving ? "Vérification…" : "Afficher mes jeux"}</button>
      {#if oncancel}<button class="pill" type="button" onclick={oncancel}>Annuler</button>{/if}
    </div>
    <small>Vos clés restent sur cet ordinateur, dans le Gestionnaire d'identification de Windows.</small>
  </form>
</main>
