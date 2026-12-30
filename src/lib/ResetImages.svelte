<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { Customs } from "./customs.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  let { customs, onclose }: { customs: Customs; onclose: () => void } = $props();

  const t = $derived(i18n.t.reset);
  const id = $props.id();
  // Le détail ne doit pas passer à zéro pendant que la fenêtre se ferme.
  const summary = untrack(() => customs.summary);
  let dialog: HTMLDialogElement;

  async function reset() {
    await customs.reset();
    dialog.close();
  }

  onMount(() => dialog.showModal());
</script>

<dialog bind:this={dialog} {onclose} role="alertdialog" aria-labelledby="{id}-title" aria-describedby="{id}-text">
  <h2 id="{id}-title">{t.title(summary.total)}</h2>
  <div id="{id}-text">
    <p>{t.explain(summary.games)}</p>
    <ul>
      {#each summary.slots.filter(({ count }) => count) as { slot, count } (slot)}
        <li><span>{i18n.t.slots[slot]}</span><strong>{i18n.number(count)}</strong></li>
      {/each}
    </ul>
    {#if summary.fromElsewhere}
      <p class="warning"><Icon name="warning" />{t.fromElsewhere(summary.fromElsewhere)}</p>
    {/if}
    {#if summary.nonSteam}<p>{t.nonSteam(summary.nonSteam)}</p>{/if}
    <p>{t.undo}</p>
  </div>
  <div class="row">
    <!-- svelte-ignore a11y_autofocus (le choix sans risque est proposé d'abord) -->
    <button class="pill" type="button" autofocus disabled={customs.removing} onclick={() => dialog.close()}>
      <Icon name="close" />{i18n.t.cancel}
    </button>
    <button class="pill danger" type="button" disabled={customs.removing} aria-busy={customs.removing} onclick={reset}>
      <Icon name={customs.removing ? "spinner" : "trash"} />{customs.removing
        ? i18n.t.removal.removing
        : t.confirm(summary.total)}
    </button>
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
  }
  ul {
    margin: 14px 0;
    padding: 0;
    border-radius: 12px;
    background: #1a1d24;
    list-style: none;
    font-size: 14px;
  }
  li {
    display: flex;
    justify-content: space-between;
    padding: 10px 14px;
  }
  li + li {
    border-top: 1px solid var(--panel-edge);
  }
  .warning {
    display: flex;
    gap: 10px;
    color: #ffd58a;
  }
  .row {
    justify-content: flex-end;
    margin-top: 22px;
  }
</style>
