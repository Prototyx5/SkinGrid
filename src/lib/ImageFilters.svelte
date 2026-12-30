<script lang="ts">
  import type { Filters } from "./api";
  import Dropdown from "./Dropdown.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";

  let { filters = $bindable() }: { filters: Filters } = $props();
  const t = $derived(i18n.t.images);

  /** Filtres qui cachent des images : ils restent visibles une fois le panneau fermé. */
  const active = $derived([
    ...(filters.nsfw_only ? [{ label: t.nsfwOnly, remove: () => (filters.nsfw_only = false) }] : []),
    ...(filters.animated ? [] : [{ label: t.noAnimated, remove: () => (filters.animated = true) }]),
  ]);
</script>

{#each active as { label, remove } (label)}
  <button class="active" aria-label={t.removeFilter(label)} title={t.removeFilter(label)} onclick={remove}>
    {label}<Icon name="close" />
  </button>
{/each}
<Dropdown class="pill" title={t.display}>
  {#snippet trigger()}<Icon name="filter" /><span class="optional">{t.display}</span><Icon name="down" />{/snippet}
  <div class="switches">
    <Switch bind:checked={filters.nsfw_only} label={t.nsfwOnly} />
    <Switch bind:checked={filters.animated} label={t.animated} />
  </div>
</Dropdown>

<style>
  .switches {
    display: grid;
    padding: 8px 18px;
  }
  .active {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 44px;
    padding: 0 14px 0 16px;
    border-radius: 22px;
    background: #2b3a5c;
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  .active:hover {
    background: #3a4d78;
  }
  .active :global(svg) {
    --size: 16px;
  }
</style>
