<script lang="ts">
  interface Props {
    label: string;
    /** Largeur de ce qui est à gauche, en pixels. */
    width: number;
    min: number;
    max: number;
    onresize: (width: number) => void;
    /** Double-clic : retour à la largeur d'origine. */
    onreset: () => void;
  }
  let { label, width, min, max, onresize, onreset }: Props = $props();

  const STEP = 24;
  /** Écart entre le pointeur et le bord au début du geste. */
  let offset = $state<number>();

  const resize = (value: number) => onresize(Math.round(Math.max(min, Math.min(value, max))));

  // `mousedown` est annulé : le navigateur glisserait sinon l'image qui passe sous le pointeur.
  function start(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    offset = event.clientX - width;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") resize(width - STEP);
    else if (event.key === "ArrowRight") resize(width + STEP);
    else return;
    event.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (un séparateur réglable se manipule au clavier) -->
<div
  class={{ active: offset !== undefined }}
  role="separator"
  tabindex="0"
  aria-orientation="vertical"
  aria-label={label}
  aria-valuenow={width}
  aria-valuemin={min}
  aria-valuemax={max}
  title={label}
  onpointerdown={start}
  onmousedown={(event) => event.preventDefault()}
  onpointermove={(event) => offset !== undefined && resize(event.clientX - offset)}
  onlostpointercapture={() => (offset = undefined)}
  ondblclick={onreset}
  onkeydown={keydown}
></div>

<style>
  div {
    display: grid;
    place-items: center;
    width: 16px;
    cursor: col-resize;
    touch-action: none;
  }
  div::before {
    content: "";
    width: 4px;
    height: 64px;
    border-radius: 2px;
    background: rgb(255 255 255 / 0.35);
    transition:
      height 0.15s,
      background 0.15s;
  }
  div:hover::before,
  div:focus-visible::before,
  .active::before {
    height: 120px;
    background: #fff;
  }
</style>
