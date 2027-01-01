<script lang="ts">
  import type { Slot } from "./api";
  import Dropdown from "./Dropdown.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Morph from "./Morph.svelte";

  interface Props {
    /** Emplacements du jeu qui ont une image personnalisée dans Steam. */
    slots: Slot[];
    busy: boolean;
    disabled: boolean;
    /** Seule l'icône est montrée. */
    compact: boolean;
    onremove: (slots: Slot[]) => void;
    /** Présent si l'app a remplacé d'autres images personnalisées. */
    onrestore?: () => void;
  }
  let { slots, busy, disabled, compact, onremove, onrestore }: Props = $props();

  const t = $derived(i18n.t);

  function choose(close: () => void, action: () => void) {
    close();
    action();
  }
</script>

<Dropdown class="pill" aria-busy={busy} {disabled} title={compact ? t.removal.open : undefined}>
  {#snippet trigger()}
    <Icon name={busy ? "spinner" : "trash"} /><span class="optional"><Morph text={busy ? t.removal.removing : t.removal.open} hold={busy} /></span><Icon name="down" />
  {/snippet}
  {#snippet children(close)}
    <div class="menu">
      <p>{t.removal.explain}</p>
      {#each slots as slot (slot)}
        <button onclick={() => choose(close, () => onremove([slot]))}><Icon name="trash" />{t.slots[slot]}</button>
      {/each}
      {#if slots.length > 1}
        <button class="all" onclick={() => choose(close, () => onremove(slots))}>
          <Icon name="trash" />{t.removal.all(slots.length)}
        </button>
      {/if}
      {#if onrestore}
        <button class="restore" onclick={() => choose(close, onrestore)}><Icon name="undo" />{t.game.restore}</button>
      {/if}
    </div>
  {/snippet}
</Dropdown>

<style>
  .menu {
    display: grid;
    width: 290px;
    padding: 8px;
  }
  p {
    padding: 6px 10px 10px;
    font-size: 13px;
    color: var(--muted);
  }
  button {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 44px;
    padding: 0 10px;
    border-radius: 9px;
    font-size: 14px;
    font-weight: 600;
    text-align: left;
  }
  button:hover {
    background: var(--panel-edge);
  }
  .restore {
    margin-top: 6px;
    border: 1px solid #3a404c;
  }
  .all {
    color: var(--danger);
  }
</style>
