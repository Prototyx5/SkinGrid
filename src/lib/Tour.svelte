<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    /** Commence par demander si la personne veut la visite. */
    offer: boolean;
    onclose: () => void;
  }
  let { offer, onclose }: Props = $props();

  const GAP = 16;
  const MARGIN = 8;

  const t = $derived(i18n.t.tour);
  const find = (id: string) => document.querySelector(`[data-tour="${id}"]`);
  let ids = $state.raw<(keyof typeof t.steps)[]>([]);

  let dialog: HTMLDialogElement;
  let card: HTMLElement;
  /** -1 : la proposition de départ. */
  let index = $state(untrack(() => (offer ? -1 : 0)));
  let hole = $state<{ left: number; top: number; width: number; height: number }>();
  let place = $state({ left: 0, top: 0 });

  const clamp = (value: number, max: number) => Math.max(GAP, Math.min(value, max - GAP));

  /** Met l'élément en lumière et pose le texte à côté, là où il y a de la place. */
  async function arrange() {
    // La hauteur du texte change d'une étape à l'autre.
    await tick();
    const { innerWidth, innerHeight } = window;
    const { offsetWidth: width, offsetHeight: height } = card;
    const target = index < 0 ? undefined : find(ids[index])?.getBoundingClientRect();
    if (!target) {
      hole = undefined;
      place = { left: (innerWidth - width) / 2, top: (innerHeight - height) / 2 };
      return;
    }
    const left = Math.max(target.left - MARGIN, 0);
    const top = Math.max(target.top - MARGIN, 0);
    const right = Math.min(target.right + MARGIN, innerWidth);
    const bottom = Math.min(target.bottom + MARGIN, innerHeight);
    hole = { left, top, width: right - left, height: bottom - top };

    const centered = { left: clamp(left, innerWidth - width), top: clamp(top, innerHeight - height) };
    if (bottom + GAP + height < innerHeight) place = { ...centered, top: bottom + GAP };
    else if (top - GAP - height > 0) place = { ...centered, top: top - GAP - height };
    else if (right + GAP + width < innerWidth) place = { ...centered, left: right + GAP };
    else if (left - GAP - width > 0) place = { ...centered, left: left - GAP - width };
    else place = { left: innerWidth - width - GAP, top: innerHeight - height - GAP };
  }

  function move(step: number) {
    if (index + step >= ids.length) dialog.close();
    else index += step;
  }

  $effect(() => {
    void [index, ids];
    arrange();
  });

  onMount(() => {
    // Une étape dont l'élément n'est pas affiché n'a rien à montrer.
    ids = (Object.keys(t.steps) as typeof ids).filter(find);
    dialog.showModal();
  });
</script>

<svelte:window onresize={arrange} />

<dialog bind:this={dialog} {onclose} aria-labelledby="tour-title" aria-describedby="tour-text">
  {#if hole}
    <div
      class="hole"
      style:left="{hole.left}px"
      style:top="{hole.top}px"
      style:width="{hole.width}px"
      style:height="{hole.height}px"
    ></div>
  {:else}
    <div class="veil"></div>
  {/if}
  <div class="card" bind:this={card} style:left="{place.left}px" style:top="{place.top}px">
    <h2 id="tour-title">{index < 0 ? t.welcome : t.steps[ids[index]]?.[0]}</h2>
    <p id="tour-text">{index < 0 ? t.offer : t.steps[ids[index]]?.[1]}</p>
    <div class="row">
      {#if index < 0}
        <button class="pill primary" onclick={() => move(1)}><Icon name="play" />{t.start}</button>
        <button class="pill" onclick={() => dialog.close()}><Icon name="close" />{t.skip}</button>
      {:else}
        <small>{t.step(index + 1, ids.length)}</small>
        {#if index + 1 < ids.length}<button class="pill" onclick={() => dialog.close()}><Icon name="close" />{t.stop}</button>{/if}
        {#if index > 0}<button class="pill" onclick={() => move(-1)}><Icon name="previous" />{t.back}</button>{/if}
        <button class="pill primary" onclick={() => move(1)}>
          {#if index + 1 < ids.length}{t.next}<Icon name="next" />{:else}<Icon name="check" />{t.finish}{/if}
        </button>
      {/if}
    </div>
  </div>
</dialog>

<style>
  dialog {
    position: fixed;
    inset: 0;
    width: 100vw;
    height: 100vh;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: 0;
    border: 0;
    overflow: hidden;
    background: none;
    color: var(--text);
  }
  dialog::backdrop {
    background: none;
  }
  .veil {
    position: absolute;
    inset: 0;
    background: rgb(10 12 16 / 0.72);
  }
  .hole {
    position: absolute;
    border-radius: 16px;
    outline: 2px solid #fff;
    box-shadow: 0 0 0 200vmax rgb(10 12 16 / 0.72);
    transition: all 0.2s;
  }
  .card {
    position: absolute;
    width: min(32rem, calc(100vw - 2rem));
    padding: 22px;
    border: 1px solid #3a404c;
    border-radius: 16px;
    background: var(--panel);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  h2 {
    font-size: 19px;
    letter-spacing: -0.01em;
  }
  p {
    margin: 8px 0 18px;
    font-size: 14px;
  }
  .row {
    align-items: center;
    gap: 8px;
  }
  small {
    margin-right: auto;
  }
</style>
