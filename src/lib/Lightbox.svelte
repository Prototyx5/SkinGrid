<script lang="ts">
  import { onMount, untrack } from "svelte";
  import type { GridImage } from "./api";
  import Icon from "./Icon.svelte";

  interface Props {
    images: GridImage[];
    start: number;
    chosenId?: number;
    onchoose: (image: GridImage) => void;
    onclose: () => void;
  }
  let { images, start, chosenId, onchoose, onclose }: Props = $props();

  let dialog: HTMLDialogElement;
  let index = $state(untrack(() => start));
  let status = $state<"loading" | "ready" | "failed">("loading");
  const image = $derived(images[index]);

  function move(step: number) {
    const next = index + step;
    if (next < 0 || next >= images.length) return;
    index = next;
    status = "loading";
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft") move(-1);
    if (event.key === "ArrowRight") move(1);
  }

  onMount(() => dialog.showModal());
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Échap ferme déjà la fenêtre) -->
<dialog
  bind:this={dialog}
  {onclose}
  onkeydown={keydown}
  onclick={(event) => event.target === event.currentTarget && dialog.close()}
  aria-label="Image en grand"
>
  <div class="stage">
    {#key image.id}
      <img
        class={{ ready: status === "ready" }}
        src={image.url}
        alt="Image {index + 1} sur {images.length}"
        onload={() => (status = "ready")}
        onerror={() => (status = "failed")}
      />
    {/key}
    {#if status === "loading"}<p role="status">Chargement…</p>{/if}
    {#if status === "failed"}<p role="alert">Cette image ne se charge pas.</p>{/if}
  </div>
  <div class="bar">
    <button class="pill" disabled={index === 0} onclick={() => move(-1)} aria-label="Image précédente">
      <Icon name="previous" />
    </button>
    <button class="pill" disabled={index === images.length - 1} onclick={() => move(1)} aria-label="Image suivante">
      <Icon name="next" />
    </button>
    <p>
      {index + 1} / {images.length}{#if image.width}, {image.width} × {image.height}{/if}{#if image.author?.name}, par {image.author.name}{/if}
    </p>
    <button
      class="pill primary"
      onclick={() => {
        if (image.id !== chosenId) onchoose(image);
        dialog.close();
      }}><Icon name="check" />{image.id === chosenId ? "Déjà choisie" : "Choisir cette image"}</button
    >
    <button class="pill" onclick={() => dialog.close()}>Fermer</button>
  </div>
</dialog>

<style>
  dialog {
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 24px;
    border: 0;
    background: rgb(10 12 16 / 0.94);
    color: var(--text);
  }
  dialog[open] {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .stage {
    flex: 1;
    min-height: 0;
    display: grid;
    place-items: center;
    pointer-events: none;
  }
  .stage > :global(*) {
    grid-area: 1 / 1;
  }
  img {
    width: 100%;
    height: 100%;
    min-height: 0;
    object-fit: contain;
    opacity: 0;
  }
  img.ready {
    opacity: 1;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: 12px;
  }
  .bar p {
    margin: 0 12px;
    font-size: 14px;
  }
</style>
