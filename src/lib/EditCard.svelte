<script lang="ts">
  import type { ComponentProps, Snippet } from "svelte";
  import { errorMessage } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import LinkedText from "./LinkedText.svelte";

  interface Props {
    icon: ComponentProps<typeof Icon>["name"];
    title: string;
    /** Rien n'est encore enregistré : le champ est ouvert et ne se referme pas. */
    missing?: boolean;
    editing: boolean;
    /** Ce qui est enregistré. */
    value: Snippet;
    help: string;
    /** Boutons placés après « Changer ». */
    actions?: Snippet;
    fields: Snippet;
    onsave: () => Promise<void>;
    oncancel: () => void;
  }
  let { icon, title, missing, editing = $bindable(), value, help, actions, fields, onsave, oncancel }: Props = $props();

  const t = $derived(i18n.t.connection);
  let saving = $state(false);
  let error = $state("");
  let change = $state<HTMLButtonElement>();

  /** Le champ qui s'ouvre reçoit le focus, sauf s'il est ouvert dès le départ. */
  function focus(form: HTMLElement) {
    if (!missing) form.querySelector("input")?.focus();
  }

  function close() {
    editing = false;
    error = "";
  }

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    saving = true;
    error = "";
    try {
      await onsave();
      close();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }

  function cancel() {
    oncancel();
    close();
    // Le bouton « Changer » n'est de retour qu'après la mise à jour de l'écran.
    requestAnimationFrame(() => change?.focus());
  }
</script>

<section aria-label={title}>
  <h3><Icon name={icon} />{title}</h3>
  {#if editing || missing}
    <form onsubmit={submit} {@attach focus}>
      {@render fields()}
      {#if error}<p role="alert">{error}</p>{/if}
      <div class="row">
        <button class="pill primary" disabled={saving} aria-busy={saving}>
          <Icon name={saving ? "spinner" : "save"} />{saving ? t.checking : t.save}
        </button>
        {#if !missing}
          <button class="pill" type="button" disabled={saving} onclick={cancel}><Icon name="close" />{i18n.t.cancel}</button>
        {/if}
      </div>
    </form>
  {:else}
    <div class="value">{@render value()}</div>
    <small><LinkedText text={help} /></small>
    <div class="row">
      <button class="pill" bind:this={change} onclick={() => (editing = true)}><Icon name="edit" />{t.change}</button>
      {@render actions?.()}
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  form {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .value {
    display: flex;
    align-items: center;
    min-height: 44px;
    font-size: 16px;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  small {
    font-size: 14px;
  }
  /* Les boutons des trois cartes restent alignés, quelle que soit la longueur des textes. */
  .row {
    margin-top: auto;
    padding-top: 8px;
  }
</style>
