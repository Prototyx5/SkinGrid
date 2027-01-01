<script lang="ts">
  import { SLOTS } from "./api";
  import Dropdown from "./Dropdown.svelte";
  import { STATES, type GameFilters, type State } from "./game-filters.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";

  let { filters }: { filters: GameFilters } = $props();
  const t = $derived(i18n.t.library);

  /** Ce que disent les filtres sur les images modifiées. */
  const byImage = $derived([
    ...(filters.whole ? [{ label: t.states.games[filters.games], remove: () => filters.clearWhole() }] : []),
    // « Non modifiés » dit déjà que chaque image est d'origine.
    ...(filters.games === "original" ? [] : SLOTS.filter((slot) => filters.slots[slot] !== "all")).map((slot) => ({
      label: `${i18n.t.slots[slot]} ${t.states[slot][filters.slots[slot]].toLowerCase()}`,
      remove: () => filters.setSlot(slot, "all"),
    })),
  ]);
  /** Étiquettes à côté du bouton. À partir de deux filtres, une seule les compte, pour tenir en général sur une ligne. */
  const chips = $derived([
    ...(byImage.length > 1
      ? [
          {
            id: "images",
            label: t.filterCount(byImage.length),
            help: t.removeFilters(byImage.map(({ label }) => label).join(", ")),
            remove: () => filters.setGames("all"),
          },
        ]
      : byImage.map(({ label, remove }) => ({ id: "images", label, help: i18n.t.images.removeFilter(label), remove }))),
    ...(filters.onlyCovered
      ? [
          {
            id: "covered",
            label: "SteamGridDB",
            help: i18n.t.images.removeFilter(t.onlyCovered),
            remove: () => (filters.onlyCovered = false),
          },
        ]
      : []),
  ]);
</script>

{#snippet choice(label: string, names: Record<State, string>, value: State, pick: (state: State) => void)}
  <div class="choice" role="group" aria-label={label}>
    <span>{label}</span>
    <div class="states">
      {#each STATES as state (state)}
        <button aria-pressed={state === value} onclick={() => pick(state)}>{names[state]}</button>
      {/each}
    </div>
  </div>
{/snippet}

<Dropdown class="pill" side="left">
  {#snippet trigger()}<Icon name="filter" />{t.filters}<Icon name="down" />{/snippet}
  <div class="content">
    {@render choice(t.games, t.states.games, filters.games, (state) => filters.setGames(state))}
    <hr />
    {#each SLOTS as slot (slot)}
      {@render choice(i18n.t.slots[slot], t.states[slot], filters.slots[slot], (state) => filters.setSlot(slot, state))}
    {/each}
    <hr />
    <Switch bind:checked={filters.onlyCovered} label={t.onlyCovered} />
  </div>
</Dropdown>
{#each chips as { id, label, help, remove } (id)}
  <button class="chip" aria-label={help} title={help} onclick={remove}>
    {label}<Icon name="close" />
  </button>
{/each}

<style>
  /* Les colonnes sont communes à toutes les lignes, quelle que soit la langue. */
  .content {
    display: grid;
    grid-template-columns: auto repeat(3, auto);
    gap: 8px 0;
    padding: 14px 18px 8px;
    font-size: 14px;
    white-space: nowrap;
  }
  .content > :global(*) {
    grid-column: 1 / -1;
  }
  .choice,
  .states {
    display: grid;
    grid-template-columns: subgrid;
    align-items: center;
  }
  .choice span {
    padding-right: 26px;
  }
  .states {
    grid-column: 2 / -1;
    padding: 3px;
    column-gap: 2px;
    border-radius: 21px;
    background: #1f232c;
  }
  .states button {
    height: 36px;
    padding: 0 11px;
    border-radius: 18px;
    font-size: 13px;
    font-weight: 600;
    color: var(--muted);
  }
  .states button:hover {
    color: #fff;
  }
  .states button[aria-pressed="true"] {
    background: var(--text);
    color: var(--bg);
  }
  hr {
    width: 100%;
    margin: 4px 0;
    border: 0;
    border-top: 1px solid var(--panel-edge);
  }
</style>
