<script lang="ts">
  import { hasStyle, STYLES, stylesOf, type Filters, type Slot, type Style } from "./api";
  import Dropdown from "./Dropdown.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import { SORTS, type Sort } from "./slot-images.svelte";
  import Switch from "./Switch.svelte";

  interface Props {
    filters: Filters;
    /** Styles voulus. Aucun : tous sont montrés. */
    styles: Style[];
    sort: Sort;
    /** Onglet ouvert. */
    slot: Slot;
  }
  let { filters = $bindable(), styles = $bindable(), sort = $bindable(), slot }: Props = $props();
  const t = $derived(i18n.t.images);
  const id = $props.id();

  const toggle = (style: Style) =>
    (styles = STYLES.filter((other) => (other === style) !== styles.includes(other)));
</script>

<Dropdown class="pill" title={t.displayHelp}>
  {#snippet trigger()}<Icon name="filter" /><span class="optional">{t.display}</span><Icon name="down" />{/snippet}
  <div class="content">
    <div class="styles" role="group" aria-labelledby="{id}-style">
      <h3 id="{id}-style">{t.style}</h3>
      {#each stylesOf(slot) as style (style)}
        <button
          aria-pressed={styles.includes(style) && hasStyle(slot, style)}
          disabled={!hasStyle(slot, style)}
          title={hasStyle(slot, style) ? undefined : slot === "icon" ? t.logosOnly : t.coversOnly}
          onclick={() => toggle(style)}>{t.styles[style]}</button
        >
      {/each}
    </div>
    <div class="switches">
      <Switch bind:checked={filters.nsfw_only} label={t.nsfwOnly} />
      <Switch bind:checked={filters.animated} label={t.animated} />
    </div>
    <label class="sort">
      {t.sort}
      <select bind:value={sort}>
        {#each SORTS as option (option)}<option value={option}>{t.sorts[option]}</option>{/each}
      </select>
    </label>
  </div>
</Dropdown>

<style>
  .content {
    display: grid;
    gap: 12px;
    width: 404px;
    padding: 16px 18px;
  }
  .styles {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  h3 {
    width: 100%;
    font-size: 14px;
    font-weight: 600;
  }
  .styles button {
    height: 36px;
    padding: 0 14px;
    border: 1px solid rgb(255 255 255 / 0.3);
    border-radius: 18px;
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }
  .styles button:hover:not(:disabled) {
    border-color: #fff;
  }
  .styles button[aria-pressed="true"] {
    border-color: var(--text);
    background: var(--text);
    color: var(--bg);
  }
  .switches {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 16px;
  }
  .sort {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding-top: 12px;
    border-top: 1px solid var(--panel-edge);
    font-size: 14px;
    font-weight: 600;
  }
  select {
    flex: 0 1 240px;
    min-width: 0;
  }
</style>
