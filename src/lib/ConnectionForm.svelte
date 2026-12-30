<script lang="ts">
  import { untrack } from "svelte";
  import { cleanKey, errorMessage, saveSetup, type Game, type Setup } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import KeyField from "./KeyField.svelte";
  import LinkedText from "./LinkedText.svelte";
  import { unsaved } from "./unsaved.svelte";

  interface Props {
    setup: Setup;
    onsaved: (games: Game[]) => void;
  }
  let { setup, onsaved }: Props = $props();

  const t = $derived(i18n.t.connection);
  const suggested = untrack(() => setup.steam_id ?? setup.accounts[0]?.steam_id ?? "");
  let profile = $state(suggested);
  let steamKey = $state("");
  let steamgriddbKey = $state("");
  let saving = $state(false);
  let error = $state("");

  $effect(() => {
    // Un des comptes proposés se rechoisit d'un clic : seul un texte tapé serait perdu.
    const typed = profile !== suggested && !setup.accounts.some((account) => account.steam_id === profile);
    unsaved.settings = !!steamKey || !!steamgriddbKey || typed;
    return () => (unsaved.settings = false);
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = "";
    try {
      onsaved(await saveSetup(profile, cleanKey(steamKey), cleanKey(steamgriddbKey)));
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }
</script>

<form onsubmit={submit}>
  <div class="cards">
    <section>
      <h2><Icon name="user" />{t.account}</h2>
      {#if setup.accounts.length}
        <fieldset>
          <legend>{t.accounts}</legend>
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
        {t.accountHint}
        <input bind:value={profile} required spellcheck="false" />
      </label>
    </section>
    <section>
      <h2><Icon name="key" />{t.steamKey}</h2>
      <small>{t.steamKeyUse}</small>
      <KeyField
        kind="steam"
        label={t.pasteKey}
        help={t.steamKeyHelp}
        bind:value={steamKey}
        saved={setup.has_steam_key}
        required={!setup.has_steam_key}
      />
    </section>
    <section>
      <h2><Icon name="key" />{t.gridKey}</h2>
      <small><LinkedText text={t.gridKeyUse} /></small>
      <KeyField
        kind="grid"
        label={t.pasteKey}
        help={t.gridKeyHelp}
        bind:value={steamgriddbKey}
        saved={setup.has_steamgriddb_key}
      />
    </section>
  </div>

  {#if error}<p role="alert">{error}</p>{/if}
  <div class="row end">
    <button class="pill primary" disabled={saving} aria-busy={saving}>
      <Icon name={saving ? "spinner" : "next"} />{saving ? t.checking : t.show}
    </button>
    <small>{t.privacy}</small>
  </div>
</form>

<style>
  form {
    display: grid;
    gap: 20px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  section > small {
    font-size: 14px;
  }
  label {
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    padding: 0;
    margin-bottom: 6px;
    font-size: 14px;
  }
  .end {
    align-items: center;
  }
</style>
