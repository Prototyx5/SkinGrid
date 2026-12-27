<script lang="ts">
  import type { Slot } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    /** Emplacements du jeu qui ont une image personnalisée dans Steam. */
    slots: Slot[];
    busy: boolean;
    disabled: boolean;
    onremove: (slots: Slot[]) => void;
    /** Présent si l'app a remplacé d'autres images personnalisées. */
    onrestore?: () => void;
  }
  let { slots, busy, disabled, onremove, onrestore }: Props = $props();

  const t = $derived(i18n.t);
  const id = $props.id();
  let open = $state(false);
  let trigger: HTMLButtonElement;

  function leave(event: FocusEvent & { currentTarget: HTMLElement }) {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) open = false;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key !== "Escape" || !open) return;
    open = false;
    trigger.focus();
  }

  function choose(action: () => void) {
    // Le bouton choisi disparaît avec le menu : le focus revient à celui qui l'a ouvert.
    trigger.focus();
    open = false;
    action();
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions (le clavier sert seulement à refermer le menu) -->
<div class="menu" tabindex="-1" onfocusout={leave} onkeydown={keydown}>
  <button
    class="pill"
    bind:this={trigger}
    aria-expanded={open}
    aria-controls={id}
    aria-busy={busy}
    {disabled}
    onclick={() => (open = !open)}
  >
    <Icon name={busy ? "spinner" : "trash"} />{busy ? t.removal.removing : t.removal.open}<Icon name="down" />
  </button>
  {#if open}
    <div class="popup" {id}>
      <p>{t.removal.explain}</p>
      {#each slots as slot (slot)}
        <button onclick={() => choose(() => onremove([slot]))}><Icon name="trash" />{t.slots[slot]}</button>
      {/each}
      {#if slots.length > 1}
        <button class="all" onclick={() => choose(() => onremove(slots))}><Icon name="trash" />{t.removal.all(slots.length)}</button>
      {/if}
      {#if onrestore}
        <button class="restore" onclick={() => choose(onrestore)}><Icon name="undo" />{t.game.restore}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
    outline: 0;
  }
  .popup {
    position: absolute;
    top: calc(100% + 8px);
    right: 0;
    display: grid;
    width: 280px;
    padding: 8px;
  }
  p {
    padding: 6px 10px 10px;
    font-size: 13px;
    color: var(--muted);
  }
  .popup button {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 42px;
    padding: 0 10px;
    border-radius: 9px;
    font-size: 14px;
    font-weight: 600;
    text-align: left;
  }
  .popup button:hover {
    background: #262b35;
  }
  .restore {
    margin-top: 6px;
    border: 1px solid #3a404c;
  }
  .all {
    color: var(--danger);
  }
</style>
