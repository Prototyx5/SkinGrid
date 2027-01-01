<script lang="ts">
  const paths = {
    search: "M18 11a7 7 0 1 1-14 0 7 7 0 0 1 14 0M20 20l-4-4",
    expand: "M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7",
    shrink: "M4 14h6v6M20 10h-6V4M10 14l-6 6M14 10l6-6",
    check: "M5 12.5l4.5 4.5L19 7.5",
    zoom: "M18 11a7 7 0 1 1-14 0 7 7 0 0 1 14 0M20 20l-4-4M11 8v6M8 11h6",
    previous: "M15 5l-7 7 7 7",
    next: "M9 5l7 7-7 7",
    undo: "M9 14L4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3",
    small: "M4 4h4v4H4zM10 4h4v4h-4zM16 4h4v4h-4zM4 10h4v4H4zM10 10h4v4h-4zM16 10h4v4h-4zM4 16h4v4H4zM10 16h4v4h-4zM16 16h4v4h-4z",
    large: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    download: "M12 4v11M7 11l5 5 5-5M5 20h14",
    apply: "M3 4h18v13H3zM8 21h8M12 7v6M9.5 10.5L12 13l2.5-2.5",
    refresh: "M20 11a8 8 0 0 0-14.5-3.5L4 9M4 4v5h5M4 13a8 8 0 0 0 14.5 3.5L20 15M20 20v-5h-5",
    settings: "M18.8 10.3L21.5 10.6L21.5 13.4L18.8 13.7L18.0 15.6L19.7 17.7L17.7 19.7L15.6 18.0L13.7 18.8L13.4 21.5L10.6 21.5L10.3 18.8L8.4 18.0L6.3 19.7L4.3 17.7L6.0 15.6L5.2 13.7L2.5 13.4L2.5 10.6L5.2 10.3L6.0 8.4L4.3 6.3L6.3 4.3L8.4 6.0L10.3 5.2L10.6 2.5L13.4 2.5L13.7 5.2L15.6 6.0L17.7 4.3L19.7 6.3L18.0 8.4zM15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
    close: "M6 6l12 12M18 6L6 18",
    external: "M13 4h7v7M20 4l-9 9M18 14v6H4V6h6",
    folder: "M3 6h6l2 2.5h10V19H3z",
    trash: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
    save: "M5 4h11l3 3v13H5zM8 4v5h7V4M8 20v-6h8v6",
    down: "M6 9l6 6 6-6",
    add: "M12 5v14M5 12h14",
    user: "M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0M4 21c0-4 3.5-6 8-6s8 2 8 6",
    signOut: "M10 4H4v16h6M15 8l4 4-4 4M19 12H9",
    show: "M2 12s3.5-6.5 10-6.5S22 12 22 12s-3.5 6.5-10 6.5S2 12 2 12M15 12a3 3 0 1 1-6 0 3 3 0 0 1 6 0",
    hide: "M2 12s3.5-6.5 10-6.5S22 12 22 12s-3.5 6.5-10 6.5S2 12 2 12M4 20L20 4",
    pause: "M8.67 5v14M15.33 5v14",
    play: "M7 5l12 7-12 7z",
    replay: "M4 4v5h5M4.5 9a8 8 0 1 1-.5 4",
    edit: "M4 20l1-4.5L16 4.5l3.5 3.5L8.5 19zM13.5 7l3.5 3.5",
    filter: "M4 7h16M7 12h10M10 17h4",
    language: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M3 12h18M12 3c3 2.6 4 5.6 4 9s-1 6.4-4 9c-3-2.6-4-5.6-4-9s1-6.4 4-9",
    import: "M7.5 3.5h13v13h-13zM3.5 8v12.5H16M14 6.8v6.4M10.8 10h6.4",
    image: "M4 5h16v14H4zM4 16l5-5 4 4 2-2 5 5M16 9.2v.1",
    key: "M13 8.5a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0M11.7 11.7L20 20M16 16l2.5-2.5",
    info: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 11v5.5M12 7.5v.1",
    clock: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M12 7v5l3.5 2",
    warning: "M12 4L2.5 20h19zM12 10v5M12 17.5v.1",
    spinner: "M12 3a9 9 0 1 0 9 9",
  };
  type Name = keyof typeof paths;
  let { name }: { name: Name } = $props();

  /**
   * Décalage qui centre le dessin à l'œil, dans la grille de 24. Le milieu géométrique d'une coche,
   * d'un triangle ou d'une flèche posée sur un trait n'est pas l'endroit où l'œil voit son centre.
   */
  const shifts: Partial<Record<Name, [x: number, y: number]>> = {
    apply: [0, -0.3],
    check: [0, -0.5],
    download: [0, -0.5],
    edit: [0, -0.5],
    folder: [0, -0.6],
    next: [-0.3, 0],
    previous: [0.3, 0],
    signOut: [1, 0],
    undo: [0, -0.5],
    user: [0, -0.5],
    warning: [0, -0.8],
  };
  /** Largeur du dessin dans la grille de 24, quand il est nettement plus étroit que les autres. */
  const widths: Partial<Record<Name, number>> = {
    check: 16,
    close: 14,
    down: 14,
    next: 10,
    pause: 10,
    play: 16,
    previous: 10,
  };
  const [x, y] = $derived(shifts[name] ?? [0, 0]);
</script>

<svg
  class={{ spin: name === "spinner" }}
  style:--drawing={widths[name] ?? 18}
  viewBox="{-x} {-y} 24 24"
  fill="none"
  stroke="currentColor"
  stroke-width="1.8"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <path d={paths[name]} />
</svg>

<style>
  svg {
    --size: 18px;
    flex: none;
    width: var(--size);
    height: var(--size);
    /* Les marges et l'écart avec le texte se comptent depuis le dessin, pas depuis son cadre vide. */
    margin-inline: round((var(--drawing) / 24 - 1) / 2 * var(--size), 1px);
  }
  .spin {
    animation: spin 0.8s linear infinite;
  }
  @keyframes spin {
    to {
      rotate: 1turn;
    }
  }
</style>
