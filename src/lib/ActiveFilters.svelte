<script lang="ts">
  import { hasStyle, stylesOf, type Filters, type Slot, type Style } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    filters: Filters;
    styles: Style[];
    /** Onglet ouvert. */
    slot: Slot;
  }
  let { filters = $bindable(), styles = $bindable(), slot }: Props = $props();
  const t = $derived(i18n.t.images);

  /** Filtres qui cachent des images : ils restent visibles une fois le panneau fermé. */
  const active = $derived([
    ...styles.filter((style) => stylesOf(slot).includes(style)).map((style) => ({
      label: t.styles[style],
      idle: !hasStyle(slot, style),
      remove: () => (styles = styles.filter((other) => other !== style)),
    })),
    ...(filters.nsfw_only ? [{ label: t.nsfwOnly, idle: false, remove: () => (filters.nsfw_only = false) }] : []),
    ...(filters.animated ? [] : [{ label: t.noAnimated, idle: false, remove: () => (filters.animated = true) }]),
  ]);
</script>

<!-- Une ligne à part : le bouton « Filtres » et son panneau ouvert ne bougent pas quand un filtre s'ajoute. -->
{#if active.length}
  <div class="active">
    {#each active as { label, idle, remove } (label)}
      <button
        class={{ idle }}
        aria-label={t.removeFilter(label)}
        title={idle ? `${t.removeFilter(label)} (${slot === "icon" ? t.logosOnly : t.coversOnly})` : t.removeFilter(label)}
        onclick={remove}
      >
        {label}<Icon name="close" />
      </button>
    {/each}
  </div>
{/if}

<style>
  .active {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 8px;
    padding: 6px 32px 4px 8px;
  }
  button {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 36px;
    padding: 0 12px 0 14px;
    border-radius: 18px;
    background: #2b3a5c;
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  button:hover {
    background: #3a4d78;
  }
  /* Ce style n'existe pas pour ce type d'image : il ne cache rien dans cet onglet. */
  .idle {
    background: #21252d;
    color: var(--muted);
  }
  button :global(svg) {
    --size: 16px;
  }
</style>
