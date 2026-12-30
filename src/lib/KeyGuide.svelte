<script lang="ts">
  import { onMount } from "svelte";
  import GuideScene, { type Scene } from "./GuideScene.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import LinkedText from "./LinkedText.svelte";

  interface Props {
    kind: "steam" | "grid";
    /** `finished` : la personne est allée au bout, elle peut coller sa clé. */
    onclose: (finished: boolean) => void;
  }
  let { kind, onclose }: Props = $props();

  /** Animation de chaque étape, dans l'ordre des textes. */
  const scenes: Record<Props["kind"], Scene[]> = {
    steam: ["signIn", "form", "phone", "copy", "paste"],
    grid: ["signIn", "create", "copy", "paste"],
  };

  const t = $derived(i18n.t.guide);
  const id = $props.id();
  let dialog: HTMLDialogElement;
  let index = $state(0);
  /** Mouvements réduits dans Windows : l'animation attend que la personne la lance. */
  let still = $state(matchMedia("(prefers-reduced-motion: reduce)").matches);
  let paused = $state(false);
  const stopped = $derived(paused || still);

  function toggle() {
    paused = !stopped;
    still = false;
  }
  let finished = false;
  const steps = $derived(t[kind].steps);
  const last = $derived(index === steps.length - 1);

  function next() {
    if (last) {
      finished = true;
      dialog.close();
    } else index++;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft" && index > 0) index--;
    if (event.key === "ArrowRight" && !last) index++;
  }

  onMount(() => dialog.showModal());
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions (Échap ferme déjà la fenêtre) -->
<dialog
  bind:this={dialog}
  onclose={() => onclose(finished)}
  onkeydown={keydown}
  onclick={(event) => event.target === event.currentTarget && dialog.close()}
  aria-labelledby="{id}-title"
>
  <div class="content">
    <div class="heading">
      <h2 id="{id}-title">{t[kind].title}</h2>
      <button class="pill icon" type="button" aria-label={i18n.t.close} title={i18n.t.close} onclick={() => dialog.close()}>
        <Icon name="close" />
      </button>
    </div>

    <div class="stage">
      {#key index}<GuideScene scene={scenes[kind][index]} {kind} {paused} {still} />{/key}
      <button
        class="playback"
        type="button"
        aria-label={stopped ? t.play : t.pause}
        title={stopped ? t.play : t.pause}
        onclick={toggle}><Icon name={stopped ? "play" : "pause"} /></button
      >
    </div>

    <div class="step" aria-live="polite">
      <small>{i18n.t.tour.step(index + 1, steps.length)}</small>
      <h3>{steps[index][0]}</h3>
      <p><LinkedText text={steps[index][1]} /></p>
    </div>

    <div class="bar">
      <button class="pill" type="button" disabled={index === 0} onclick={() => index--}>
        <Icon name="previous" />{i18n.t.tour.back}
      </button>
      <div class="dots" aria-hidden="true">
        {#each steps as step, number (step)}<span class={{ current: number === index }}></span>{/each}
      </div>
      <!-- svelte-ignore a11y_autofocus (une fenêtre qui s'ouvre place le focus sur son action principale) -->
      <button class="pill primary" type="button" autofocus onclick={next}>
        {#if last}<Icon name="check" />{t.finish}{:else}{i18n.t.tour.next}<Icon name="next" />{/if}
      </button>
    </div>
  </div>
</dialog>

<style>
  dialog {
    /* Le dessin y tient à sa taille d'origine, 480 × 244. */
    width: min(530px, calc(100vw - 32px));
    max-height: calc(100vh - 32px);
    padding: 0;
    border: 1px solid #3a404c;
    border-radius: 20px;
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  dialog::backdrop {
    background: rgb(10 12 16 / 0.7);
  }
  .content {
    display: grid;
    gap: 18px;
    padding: 20px 24px 24px;
  }
  .heading,
  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  h2 {
    font-size: 21px;
    letter-spacing: -0.02em;
  }
  h3 {
    margin: 2px 0 6px;
    font-size: 17px;
  }
  .stage {
    position: relative;
    border-radius: 14px;
    overflow: hidden;
    background: linear-gradient(140deg, #1d2a44, #10131a 70%);
  }
  .playback {
    position: absolute;
    right: 10px;
    bottom: 10px;
    display: grid;
    place-items: center;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: rgb(10 12 16 / 0.8);
  }
  .playback:hover {
    background: #3a404c;
  }
  /* Même hauteur à chaque étape : les boutons ne bougent pas sous la souris. */
  .step {
    min-height: 130px;
  }
  p {
    font-size: 14px;
  }
  .dots {
    display: flex;
    gap: 8px;
  }
  .dots span {
    width: 8px;
    height: 8px;
    border-radius: 4px;
    background: #4b5361;
    transition: width 0.2s;
  }
  .dots .current {
    width: 22px;
    background: #fff;
  }
</style>
