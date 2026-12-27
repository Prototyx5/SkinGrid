<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { onMount } from "svelte";
  import { errorMessage, getSetup, openLink, setLanguage, type Game } from "./api";
  import ConnectionForm from "./ConnectionForm.svelte";
  import type { Customs } from "./customs.svelte";
  import { i18n, languages, type Language } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import LinkedText from "./LinkedText.svelte";
  import ResetImages from "./ResetImages.svelte";
  import Switch from "./Switch.svelte";
  import { updates } from "./updates.svelte";

  interface Props {
    customs: Customs;
    onsaved: (games: Game[]) => void;
    ontour: () => void;
    onclose: () => void;
  }
  let { customs, onsaved, ontour, onclose }: Props = $props();

  const t = $derived(i18n.t.preferences);
  let dialog: HTMLDialogElement;
  let error = $state("");
  let saving = $state(false);
  let resetting = $state(false);

  async function attempt(action: () => Promise<void>) {
    error = "";
    saving = true;
    try {
      await action();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }

  const choose = (language: Language) =>
    attempt(async () => {
      await setLanguage(language);
      i18n.language = language;
    });

  onMount(() => dialog.showModal());
</script>

<dialog bind:this={dialog} {onclose} aria-labelledby="settings-title">
  <div class="heading">
    <h2 id="settings-title">{i18n.t.settings}</h2>
    <button class="pill" onclick={() => dialog.close()}><Icon name="close" />{i18n.t.close}</button>
  </div>
  {#if error}<p role="alert">{error}</p>{/if}

  <section>
    <h3>{t.language}</h3>
    <div class="tabs" role="group" aria-label={t.language}>
      {#each languages as { id, name } (id)}
        <button lang={id} aria-pressed={i18n.language === id} onclick={() => choose(id)}>{name}</button>
      {/each}
    </div>
  </section>

  <section>
    <h3>{t.images}</h3>
    <Switch
      bind:checked={() => customs.keep, (keep) => attempt(() => customs.setKeep(keep))}
      disabled={saving}
      label={t.keep}
    />
    <small>{t.keepHelp}</small>
    <small class="folder">
      {#if customs.error}{customs.error}{:else}<LinkedText text={t.found(customs.count, customs.folder)} />{/if}
    </small>
    {#if !customs.error}
      <button
        class="pill danger"
        disabled={!customs.summary.total || customs.removing}
        onclick={() => (resetting = true)}><Icon name="trash" />{i18n.t.reset.open}</button
      >
      {#if customs.removalError}<p role="alert">{customs.removalError}</p>{/if}
      <div role="status" class="removal">
        {#if customs.removal}
          <small>{i18n.t.removal.message(customs.removal)}</small>
          {#if customs.removal.removed}
            <button class="pill" disabled={customs.removing} onclick={customs.undoRemoval}>
              <Icon name="undo" />{i18n.t.removal.undo}
            </button>
          {/if}
        {:else if !customs.summary.total}
          <small>{i18n.t.reset.nothing}</small>
        {/if}
      </div>
    {/if}
  </section>

  <section>
    <h3>{t.tour}</h3>
    <small>{t.tourHelp}</small>
    <button
      class="pill"
      onclick={() => {
        dialog.close();
        ontour();
      }}><Icon name="play" />{t.startTour}</button
    >
  </section>

  <section>
    <h3>{i18n.t.update.title}</h3>
    {#if updates.available}
      <p>{i18n.t.update.available(updates.available.version)}</p>
      <small>{i18n.t.update.help}</small>
      <button class="pill primary" onclick={() => attempt(() => openLink(updates.available!.url))}>
        <Icon name="external" />{i18n.t.update.download}
      </button>
    {:else}
      {#await getVersion() then version}<small>{i18n.t.version(version)}</small>{/await}
      {#if updates.error}
        <p role="alert">{updates.error}</p>
      {:else if updates.checked}
        <small role="status">{i18n.t.update.latest}</small>
      {/if}
      <button class="pill" disabled={updates.checking} aria-busy={updates.checking} onclick={() => updates.check()}>
        <Icon name={updates.checking ? "spinner" : "refresh"} />{updates.checking ? i18n.t.update.checking : i18n.t.update.check}
      </button>
    {/if}
  </section>

  <section>
    <h3>{t.connection}</h3>
    {#await getSetup() then setup}
      <ConnectionForm {setup} submitLabel={i18n.t.connection.save} submitIcon="save" {onsaved} />
    {:catch e}
      <p role="alert">{errorMessage(e)}</p>
    {/await}
  </section>
</dialog>
{#if resetting}<ResetImages {customs} onclose={() => (resetting = false)} />{/if}

<style>
  dialog {
    width: min(36rem, calc(100vw - 4rem));
    max-height: calc(100vh - 4rem);
    padding: 0 28px 28px;
    border: 1px solid #3a404c;
    border-radius: 20px;
    background: #12151b;
    color: var(--text);
  }
  dialog::backdrop {
    background: rgb(10 12 16 / 0.7);
  }
  .heading {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 22px 0 14px;
    background: inherit;
  }
  h2 {
    font-size: 24px;
    letter-spacing: -0.02em;
  }
  h3 {
    margin: 0 0 4px;
    font-size: 16px;
  }
  section {
    display: grid;
    justify-items: start;
    gap: 8px;
    padding: 20px 0;
    border-top: 1px solid #262b35;
  }
  section > :global(form) {
    justify-self: stretch;
  }
  .removal {
    display: grid;
    justify-items: start;
    gap: 8px;
  }
  .folder {
    overflow-wrap: anywhere;
  }
</style>
