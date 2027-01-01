<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { GLIDE, MorphText, MOVE } from "./morph";

  /** Texte qui se transforme sur place : les lettres communes glissent, les autres s'effacent ou arrivent. */
  interface Props {
    text: string;
    /** Le texte peut passer à la ligne. */
    lines?: boolean;
    /** Le bouton ne rétrécit pas pendant ce texte, qui ne reste qu'un instant. */
    hold?: boolean;
    /** Un changement attend la fin du précédent : pour un compteur rapide. */
    wait?: boolean;
  }
  let { text, lines = false, hold = false, wait = false }: Props = $props();
  let root: HTMLElement;
  let morph: MorphText | undefined;
  let held: HTMLElement | undefined;

  function show(text: string, hold: boolean) {
    if (hold && !held) {
      held = root.closest<HTMLElement>(".pill") ?? undefined;
      if (held) held.style.minWidth = `${held.offsetWidth}px`;
    }
    if (!held || hold) return morph!.set(text);

    const button = held;
    const from = button.offsetWidth;
    held = undefined;
    button.style.minWidth = "";
    morph!.set(text);
    // La largeur d'arrivée se mesure à la fin de l'animation du texte.
    const running = root.getAnimations();
    for (const animation of running) animation.currentTime = MOVE;
    const to = button.offsetWidth;
    for (const animation of running) animation.currentTime = 0;
    if (running.length) button.animate([{ minWidth: `${from}px` }, { minWidth: `${to}px` }], { duration: MOVE, easing: GLIDE });
  }

  onMount(() => {
    morph = new MorphText(root, lines, wait);
    untrack(() => show(text, hold));
    return () => morph?.stop();
  });
  $effect(() => {
    const [value, keep] = [text, hold];
    untrack(() => show(value, keep));
  });
</script>

<span class={["morph", { lines }]} bind:this={root}></span>

<style>
  .morph {
    position: relative;
    display: inline-block;
    white-space: pre;
    text-align: left;
  }
  .lines {
    display: block;
    white-space: normal;
  }
  .morph > :global(.fly) {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }
  .morph > :global(.fly > span) {
    position: absolute;
    white-space: pre;
  }
</style>
