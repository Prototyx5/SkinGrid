<script lang="ts">
  import Avatar from "./Avatar.svelte";
  import { hasStyle, stylesOf, type Author, type Filters, type Slot, type Style } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    filters: Filters;
    styles: Style[];
    /** Onglet ouvert. */
    slot: Slot;
    /** Seul auteur montré. */
    author?: Author;
    /** Images de cet auteur pour ce jeu, tous types confondus. */
    count: number;
    searching: boolean;
    onretry?: () => void;
    onallauthors: () => void;
  }
  let { filters = $bindable(), styles = $bindable(), slot, author, count, searching, onretry, onallauthors }: Props = $props();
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
{#if author || active.length}
  <div class="active">
    {#if author}
      <!-- Le nom cliqué vient de disparaître : le clavier reprend d'ici. -->
      <button class="author" title={t.allAuthors} aria-label="{t.author(author.name ?? "")}. {t.allAuthors}" onclick={onallauthors} {@attach (chip) => chip.focus()}>
        <Avatar src={author.avatar} /><span>{t.author(author.name ?? "")}</span><Icon name="close" />
      </button>
      <p role="status">
        {#if onretry}{t.authorFailed}{:else if searching}<Icon name="spinner" />{t.authorSearch}{:else}{t.authorCount(count)}{/if}
      </p>
      {#if onretry}<button onclick={onretry}><Icon name="refresh" />{i18n.t.retry}</button>{/if}
    {/if}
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
    align-items: center;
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
  .author {
    --avatar: 24px;
    min-width: 0;
    max-width: 100%;
    padding-left: 6px;
  }
  .author span {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  p {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 8px 0 4px;
    color: var(--muted);
    font-size: 14px;
  }
  button > :global(svg) {
    --size: 16px;
  }
</style>
