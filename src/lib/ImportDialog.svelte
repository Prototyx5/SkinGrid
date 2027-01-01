<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { errorMessage, type GridImage, type Slot } from "./api";
  import {
    closestSlot,
    cropped,
    fits,
    inside,
    isFree,
    isSmall,
    keepWhole,
    narrowest,
    outputSize,
    pull,
    ratioOf,
    resize,
    whole,
    widest,
    type Crop,
    type Source,
  } from "./crop";
  import { dragScroll } from "./drag";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";
  import { unsaved } from "./unsaved.svelte";

  interface Props {
    source: Source;
    /** Emplacements que ce jeu peut recevoir. */
    slots: Slot[];
    /** Réglages d'une image déjà placée, que la personne veut modifier. */
    start?: { slot: Slot; crop?: Crop; nsfw?: boolean };
    onuse: (image: GridImage, slot: Slot) => void;
    onclose: () => void;
  }
  let { source, slots, start, onuse, onclose }: Props = $props();

  const t = $derived(i18n.t.import);
  const id = $props.id();
  // La fenêtre est recréée pour chaque image.
  const detected = untrack(() => closestSlot(source, slots));
  let dialog: HTMLDialogElement;
  let picture: HTMLImageElement;
  let slot = $state<Slot>(untrack(() => start?.slot ?? detected));
  let crop = $state.raw<Crop>(untrack(() => start?.crop ?? whole(source, slot)));
  let cropping = $state(untrack(() => (start ? !!start.crop : !source.animated && !fits(source, detected))));
  let nsfw = $state(untrack(() => start?.nsfw ?? false));
  let saving = $state(false);
  let error = $state("");

  const right = $derived(fits(source, slot));
  const size = $derived(cropping ? outputSize(slot, crop) : source);

  function place(value: Slot) {
    if (value === slot) return;
    slot = value;
    crop = whole(source, value);
    cropping = !source.animated && !fits(source, value);
  }

  /** Taille de l'image à l'écran, pour qu'elle tienne dans la zone. */
  let stage = $state<DOMRectReadOnly>();
  const scale = $derived(
    stage ? Math.min(stage.width / source.width, stage.height / source.height) : 0,
  );

  /** Geste en cours : l'écart entre le pointeur et le cadre, ou le coin tiré. */
  let drag: { x: number; y: number; corner?: { left: boolean; top: boolean } } | undefined;
  function point(event: PointerEvent) {
    const box = picture.getBoundingClientRect();
    return { x: (event.clientX - box.left) / scale, y: (event.clientY - box.top) / scale };
  }
  function grab(event: PointerEvent & { currentTarget: HTMLElement }) {
    if (event.button !== 0) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    const { x, y } = point(event);
    const corner = (event.target as HTMLElement).dataset.corner;
    drag = {
      x: x - crop.x,
      y: y - crop.y,
      corner: corner ? { left: corner.includes("left"), top: corner.includes("top") } : undefined,
    };
  }
  function move(event: PointerEvent) {
    if (!drag) return;
    const to = point(event);
    crop = drag.corner
      ? pull(source, slot, crop, drag.corner, to)
      : inside(source, slot, { ...crop, x: to.x - drag.x, y: to.y - drag.y });
  }

  function keydown(event: KeyboardEvent) {
    const step = widest(source, slot) / (event.shiftKey ? 10 : 50);
    const moves: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, -step],
      ArrowDown: [0, step],
    };
    if (moves[event.key]) {
      const [x, y] = moves[event.key];
      crop = inside(source, slot, { ...crop, x: crop.x + x, y: crop.y + y });
    } else if (event.key === "+" || event.key === "=") crop = resize(source, slot, crop, crop.width + step);
    else if (event.key === "-") crop = resize(source, slot, crop, crop.width - step);
    else return;
    event.preventDefault();
  }

  async function use() {
    if (saving) return;
    saving = true;
    error = "";
    try {
      const image = cropping ? await cropped(picture, source, slot, crop) : keepWhole(source);
      // Sans réponse de la personne, SteamGridDB peut encore reconnaître l'image.
      onuse({ ...image, nsfw: nsfw || undefined }, slot);
      dialog.close();
    } catch (e) {
      error = errorMessage(e);
    } finally {
      saving = false;
    }
  }

  onMount(() => {
    dialog.showModal();
    unsaved.importing = true;
    return () => (unsaved.importing = false);
  });
</script>

<dialog bind:this={dialog} {onclose} aria-labelledby="{id}-title">
  <div class="stage">
    <div class="area" bind:contentRect={stage}>
      <div class="image" style:width="{source.width * scale}px" style:height="{source.height * scale}px">
        <img bind:this={picture} src={source.url} alt="" crossorigin="anonymous" />
        {#if cropping}
          <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions (le cadre se déplace aussi au clavier) -->
          <div
            class="frame"
            role="group"
            tabindex="0"
            aria-label={t.frame}
            style:left="{crop.x * scale}px"
            style:top="{crop.y * scale}px"
            style:width="{crop.width * scale}px"
            style:height="{(crop.width / ratioOf(slot)) * scale}px"
            onpointerdown={grab}
            onpointermove={move}
            onlostpointercapture={() => (drag = undefined)}
            onkeydown={keydown}
            onwheel={(event) => (crop = resize(source, slot, crop, crop.width * (event.deltaY > 0 ? 1.06 : 0.94)))}
          >
            {#each ["top-left", "top-right", "bottom-left", "bottom-right"] as corner (corner)}
              <i class={corner} data-corner={corner}></i>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>

  <div class="side" {@attach dragScroll("y")}>
    <h2 id="{id}-title">{t.title}</h2>
    <p>{t.where}</p>
    <div class="slots" role="group" aria-label={i18n.t.images.types}>
      {#each slots as option (option)}
        <button aria-pressed={slot === option} title={i18n.t.slotHelp[option]} onclick={() => place(option)}>
          <span class="shape"><i class={{ free: isFree(option) }} style:width="{ratioOf(option) < 1 ? 20 : ratioOf(option) === 1 ? 24 : 48}px" style:aspect-ratio={ratioOf(option)}></i></span>
          {i18n.t.slots[option]}
          {#if option === detected}<small>{t.suggested}</small>{/if}
        </button>
      {/each}
    </div>

    <div class="crop">
      {#if isFree(slot)}
        <p>{t.free}</p>
      {:else if source.animated}
        <p>{right ? t.right : t.animated}</p>
      {:else}
        <Switch bind:checked={cropping} label={t.crop} />
        {#if cropping}
          <input
            type="range"
            aria-label={t.size}
            min={narrowest(source, slot)}
            max={widest(source, slot)}
            step="any"
            bind:value={() => crop.width, (width) => (crop = resize(source, slot, crop, width))}
          />
        {:else}
          <p>{right ? t.right : t.wrong}</p>
        {/if}
      {/if}
      <p class="size">
        {t.result(size.width, size.height)}
        {#if isSmall(slot, size.width)}<span class="small"><Icon name="warning" />{t.small}</span>{/if}
      </p>
    </div>

    <Switch bind:checked={nsfw} label={t.nsfw} />

    {#if error}<p role="alert">{error}</p>{/if}
    <div class="row">
      <!-- svelte-ignore a11y_autofocus (une fenêtre qui s'ouvre place le focus sur son action principale) -->
      <button class="pill primary" autofocus aria-disabled={saving} aria-busy={saving} onclick={use}>
        <Icon name={saving ? "spinner" : "check"} />{t.use}
      </button>
      <button class="pill" onclick={() => dialog.close()}><Icon name="close" />{i18n.t.cancel}</button>
    </div>
  </div>
</dialog>

<style>
  dialog {
    width: min(1000px, calc(100vw - 32px));
    height: min(640px, calc(100vh - 32px));
    max-height: none;
    padding: 0;
    border: 1px solid #3a404c;
    border-radius: 20px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
    overflow: hidden;
  }
  dialog[open] {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 392px;
  }
  dialog::backdrop {
    background: rgb(10 12 16 / 0.7);
  }
  .stage {
    min-height: 0;
    display: grid;
    padding: 28px;
    background: #0b0d12;
  }
  .area {
    min-width: 0;
    min-height: 0;
    display: grid;
    place-items: center;
  }
  .image {
    position: relative;
    /* Le voile autour du cadre s'arrête au bord de l'image. */
    overflow: hidden;
    border-radius: 6px;
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
  }
  .frame {
    position: absolute;
    border: 2px solid #fff;
    box-shadow: 0 0 0 4000px rgb(10 12 16 / 0.68);
    cursor: move;
    touch-action: none;
  }
  .frame:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -4px;
  }
  .frame i {
    position: absolute;
    width: 28px;
    height: 28px;
  }
  /* Le coin visible est plus petit que la zone à attraper. */
  .frame i::before {
    content: "";
    position: absolute;
    inset: -2px;
    width: 16px;
    height: 16px;
    border: 5px solid #fff;
  }
  .top-left {
    inset: 0 auto auto 0;
    cursor: nwse-resize;
  }
  .top-left::before {
    border-width: 5px 0 0 5px !important;
  }
  .top-right {
    inset: 0 0 auto auto;
    cursor: nesw-resize;
  }
  .top-right::before {
    left: auto !important;
    border-width: 5px 5px 0 0 !important;
  }
  .bottom-left {
    inset: auto auto 0 0;
    cursor: nesw-resize;
  }
  .bottom-left::before {
    top: auto !important;
    border-width: 0 0 5px 5px !important;
  }
  .bottom-right {
    inset: auto 0 0 auto;
    cursor: nwse-resize;
  }
  .bottom-right::before {
    top: auto !important;
    left: auto !important;
    border-width: 0 5px 5px 0 !important;
  }

  .side {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    padding: 28px;
    overflow-y: auto;
  }
  h2 {
    font-size: 21px;
    letter-spacing: -0.02em;
  }
  p {
    font-size: 14px;
    color: var(--muted);
  }
  .slots {
    display: grid;
    gap: 6px;
  }
  .slots button {
    display: flex;
    align-items: center;
    gap: 12px;
    height: 46px;
    padding: 0 14px;
    border: 1px solid #3a404c;
    border-radius: 12px;
    font-size: 14px;
    font-weight: 600;
  }
  .slots button:hover {
    border-color: #fff;
  }
  .slots [aria-pressed="true"] {
    border-color: var(--accent);
    box-shadow: inset 0 0 0 1px var(--accent);
    background: #1b2740;
  }
  .slots small {
    margin-left: auto;
    font-size: 12px;
    font-weight: 400;
  }
  .shape {
    display: grid;
    place-items: center;
    width: 48px;
    height: 32px;
  }
  .shape i {
    border: 2px solid currentColor;
    border-radius: 3px;
  }
  .shape .free {
    border-style: dashed;
  }
  .crop {
    display: grid;
    gap: 6px;
  }
  input[type="range"] {
    width: 100%;
    height: 28px;
    margin: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }
  .size {
    color: var(--text);
  }
  .small {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
    color: #ffd48a;
  }
  .row {
    margin-top: auto;
    padding-top: 4px;
  }
  /* Fenêtre basse : les boutons du bas restent visibles sans défiler. */
  @media (max-height: 700px) {
    .side {
      gap: 10px;
      padding-block: 18px;
    }
    .slots button {
      height: 44px;
    }
  }
</style>
