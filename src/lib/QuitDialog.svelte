<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { quit } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import { unsaved } from "./unsaved.svelte";

  const t = $derived(i18n.t.quit);
  const id = $props.id();
  // Le texte ne doit pas changer pendant que la fenêtre se ferme.
  const { images, importing, settings } = untrack(() => ({
    images: unsaved.images,
    importing: unsaved.importing,
    settings: unsaved.settings,
  }));
  let dialog: HTMLDialogElement;

  onMount(() => dialog.showModal());
</script>

<dialog
  bind:this={dialog}
  onclose={() => (unsaved.asking = false)}
  role="alertdialog"
  aria-labelledby="{id}-title"
  aria-describedby="{id}-text"
>
  <h2 id="{id}-title">{t.title}</h2>
  <div id="{id}-text">
    {#if images.count}<p>{t.images(images.count, images.games)}</p>{/if}
    {#if importing}<p>{t.importing}</p>{/if}
    {#if settings}<p>{t.settings}</p>{/if}
  </div>
  <div class="row">
    <!-- svelte-ignore a11y_autofocus (le choix sans risque est proposé d'abord) -->
    <button class="pill" autofocus onclick={() => dialog.close()}><Icon name="undo" />{t.stay}</button>
    <button class="pill danger" onclick={() => quit()}><Icon name="close" />{t.leave}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(31rem, calc(100vw - 2rem));
    padding: 26px;
    border: 1px solid #3a404c;
    border-radius: 20px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  dialog::backdrop {
    background: rgb(10 12 16 / 0.7);
  }
  h2 {
    font-size: 21px;
    letter-spacing: -0.02em;
  }
  p {
    margin-top: 12px;
    font-size: 14px;
    text-wrap: pretty;
  }
  .row {
    justify-content: flex-end;
    margin-top: 22px;
  }
</style>
