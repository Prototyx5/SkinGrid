<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
  import { onMount, type ComponentProps } from "svelte";
  import { errorMessage, getSetup, openLink, setLanguage, type Game } from "./api";
  import ConnectionForm from "./ConnectionForm.svelte";
  import type { Customs } from "./customs.svelte";
  import { i18n, languages, type Language } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import LinkedText from "./LinkedText.svelte";
  import RestartSteam from "./RestartSteam.svelte";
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
  /** Une clé ou un compte a été saisi sans être enregistré. */
  let dirty = $state(false);
  /** Ce que la personne allait faire en quittant les réglages, en attente de sa réponse. */
  let leaving = $state<() => void>();

  function leave(action = () => {}) {
    if (dirty && !leaving) {
      leaving = action;
      return;
    }
    dialog.close();
    action();
  }

  function cancel(event: Event) {
    if (event.target !== dialog || !dirty) return;
    // Échap ne doit pas effacer une clé qui vient d'être collée.
    event.preventDefault();
    leave();
  }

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

{#snippet title(icon: ComponentProps<typeof Icon>["name"], text: string)}
  <h3><Icon name={icon} />{text}</h3>
{/snippet}

<dialog bind:this={dialog} {onclose} oncancel={cancel} aria-labelledby="settings-title">
  <header>
    <h2 id="settings-title">{i18n.t.settings}</h2>
    {#if leaving}
      <div class="leaving" role="alert">
        <span>{t.unsaved}</span>
        <button class="pill" onclick={() => (leaving = undefined)}><Icon name="undo" />{t.stay}</button>
        <button class="pill danger" onclick={() => leave(leaving)}><Icon name="trash" />{t.discard}</button>
      </div>
    {:else}
      <button class="pill" onclick={() => leave()}><Icon name="close" />{i18n.t.close}</button>
    {/if}
  </header>

  <div class="cards">
    {#if error}<p role="alert" class="error">{error}</p>{/if}

    <section class="connection">
      {@render title("key", t.connection)}
      {#await getSetup() then setup}
        <ConnectionForm {setup} submitLabel={i18n.t.connection.save} submitIcon="save" bind:dirty {onsaved} />
      {:catch e}
        <p role="alert">{errorMessage(e)}</p>
      {/await}
    </section>

    <section class="images">
      {@render title("image", t.images)}
      <Switch
        bind:checked={() => customs.keep, (keep) => attempt(() => customs.setKeep(keep))}
        disabled={saving}
        label={t.keep}
      />
      <small>{t.keepHelp}</small>
      <hr />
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
        <div class="removal"><RestartSteam /></div>
      {/if}
    </section>

    <section>
      {@render title("language", t.language)}
      <div class="tabs" role="group" aria-label={t.language}>
        {#each languages as { id, name } (id)}
          <button lang={id} aria-pressed={i18n.language === id} onclick={() => choose(id)}>{name}</button>
        {/each}
      </div>
    </section>

    <section>
      {@render title("play", t.tour)}
      <small>{t.tourHelp}</small>
      <button class="pill" onclick={() => leave(ontour)}><Icon name="play" />{t.startTour}</button>
    </section>

    <section>
      {@render title("info", i18n.t.update.title)}
      {#if updates.available}
        <p>{i18n.t.update.available(updates.available.version)}</p>
        <small>{i18n.t.update.help}</small>
        <button class="pill primary" onclick={() => attempt(() => openLink(updates.available!.url))}>
          <Icon name="external" />{i18n.t.update.download}
        </button>
      {:else}
        {#if updates.error}
          <p role="alert">{updates.error}</p>
        {:else}
          <small role="status">
            {#await getVersion() then version}{i18n.t.version(version)}.{/await}
            {#if updates.checked}{i18n.t.update.latest}{/if}
          </small>
        {/if}
        <button class="pill" disabled={updates.checking} aria-busy={updates.checking} onclick={() => updates.check()}>
          <Icon name={updates.checking ? "spinner" : "refresh"} />{updates.checking
            ? i18n.t.update.checking
            : i18n.t.update.check}
        </button>
      {/if}
    </section>
  </div>
</dialog>
{#if resetting}<ResetImages {customs} onclose={() => (resetting = false)} />{/if}

<style>
  /* Les réglages prennent toute la fenêtre, comme le reste de l'app. */
  dialog {
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    background: var(--bg);
    color: var(--text);
  }
  header {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    min-height: 76px;
    padding: 0 32px;
    background: var(--bg);
  }
  .leaving {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 10px;
    font-size: 14px;
  }
  h2 {
    font-size: 32px;
    letter-spacing: -0.02em;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 20px;
    padding: 12px 32px 32px;
  }
  section {
    grid-column: span 2;
    display: grid;
    align-content: start;
    justify-items: start;
    gap: 12px;
    padding: 24px 28px 28px;
    border-radius: 20px;
    background: #12151b;
  }
  .connection {
    grid-column: span 4;
  }
  .error {
    grid-column: 1 / -1;
  }
  @media (max-width: 1180px) {
    .connection,
    .images {
      grid-column: span 3;
    }
  }
  h3 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0 0 4px;
    font-size: 18px;
  }
  h3 :global(svg) {
    /* Les lettres du titre sont un demi-pixel au-dessus du milieu de leur ligne. */
    translate: 0 -0.5px;
  }
  section > :global(form) {
    justify-self: stretch;
  }
  hr {
    width: 100%;
    margin: 6px 0;
    border: 0;
    border-top: 1px solid #262b35;
  }
  .removal {
    display: grid;
    justify-items: start;
    gap: 8px;
  }
  .removal:empty {
    display: none;
  }
  .folder {
    overflow-wrap: anywhere;
  }
</style>
