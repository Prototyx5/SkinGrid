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
  };
  let { name }: { name: keyof typeof paths } = $props();
</script>

<svg
  width="18"
  height="18"
  viewBox="0 0 24 24"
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
    flex: none;
  }
</style>
