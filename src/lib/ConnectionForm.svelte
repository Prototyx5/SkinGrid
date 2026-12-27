<script lang="ts">
  import { untrack } from "svelte";
  import { errorMessage, saveSetup, type Game, type Setup } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import KeyField from "./KeyField.svelte";

  interface Props {
    setup: Setup;
    submitLabel: string;
    submitIcon: "save" | "next";
    onsaved: (games: Game[]) => void;
  }
  let { setup, submitLabel, submitIcon, onsaved }: Props = $props();

  const t = $derived(i18n.t.connection);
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

<form onsubmit={submit}>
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
    {t.account}
    <input bind:value={profile} required spellcheck="false" placeholder={t.accountHint} />
  </label>

  <KeyField
    kind="steam"
    label={t.steamKey}
    help={t.steamKeyHelp}
    bind:value={steamKey}
    saved={setup.has_steam_key}
    required={!setup.has_steam_key}
  />
  <KeyField
    kind="grid"
    label={t.gridKey}
    help={t.gridKeyHelp}
    bind:value={steamgriddbKey}
    saved={setup.has_steamgriddb_key}
  />

  {#if error}<p role="alert">{error}</p>{/if}

  <button class="pill primary" disabled={saving} aria-busy={saving}>
    <Icon name={saving ? "spinner" : submitIcon} />{saving ? t.checking : submitLabel}
  </button>
  <small>{t.privacy}</small>
</form>

<style>
  form {
    display: grid;
    gap: 1.1rem;
  }
  label {
    display: grid;
    gap: 0.35rem;
  }
  form :global(input) {
    width: 100%;
    padding: 0.65rem 1rem;
    border: 1px solid #3a404c;
    border-radius: 12px;
    background: #1a1d24;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
  }
  legend {
    padding: 0;
    margin-bottom: 0.4rem;
  }
  .primary {
    justify-self: start;
  }
</style>
