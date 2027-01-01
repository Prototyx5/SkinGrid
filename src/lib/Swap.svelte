<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { reduced } from "./morph";

  /** Icône et texte remplacés d'un bloc quand ils disent autre chose : l'ancien part, puis le nouveau arrive. */
  interface Props {
    /** Change quand le contenu dit autre chose. */
    id: string;
    /** Le texte peut passer à la ligne : la largeur ne s'anime pas. */
    lines?: boolean;
    /** Chaque contenu garde sa couleur : celui qui part ne prend pas celle du suivant. */
    color?: string;
    children: Snippet;
  }
  let { id, lines = false, color, children }: Props = $props();
  let root: HTMLElement;
  let before = 0;
  const WIDTH = { duration: 380, easing: "cubic-bezier(0.3, 0, 0.2, 1)" };

  const linear = (t: number) => t;
  const settle = (t: number) => 1 - (1 - t) ** 3;
  function roll(_: Element, { enter }: { enter: boolean }) {
    return {
      duration: reduced.matches ? 0 : enter ? 460 : 220,
      delay: enter && !reduced.matches ? 200 : 0,
      easing: enter ? settle : linear,
      css: (t: number, u: number) => `opacity: ${t}; transform: translateY(${((enter ? u : -u) * 0.55).toFixed(3)}em)`,
    };
  }

  $effect.pre(() => {
    void id;
    before = untrack(() => root?.offsetWidth ?? 0);
  });
  $effect(() => {
    void id;
    untrack(() => {
      const after = (root.lastElementChild as HTMLElement).offsetWidth;
      const button = root.closest<HTMLElement>(".pill");
      if (button?.style.minWidth) {
        // Le bouton gardait sa largeur pendant l'attente : il rejoint la nouvelle sans saut.
        const held = button.style.minWidth;
        button.style.minWidth = "";
        const next = button.offsetWidth - root.offsetWidth + after;
        if (!reduced.matches) button.animate([{ minWidth: held }, { minWidth: `${next}px` }], WIDTH);
      }
      if (lines || !before || before === after || reduced.matches) return;
      root.animate([{ width: `${before}px` }, { width: `${after}px` }], WIDTH);
    });
  });
</script>

<span class={["swap", { lines }]} bind:this={root}>
  {#key id}
    <span class="unit" in:roll={{ enter: true }} out:roll={{ enter: false }}>
      <span class="ink" style:color>{@render children()}</span>
    </span>
  {/key}
</span>

<style>
  .swap {
    display: inline-grid;
    gap: inherit;
    align-items: start;
    justify-items: start;
  }
  /* Dans un bouton, l'ancien texte s'efface sur place au lieu de glisser avec le bord. */
  :global(.pill) > .swap {
    justify-content: center;
    justify-items: center;
  }
  .unit {
    grid-area: 1 / 1;
    display: inline-flex;
    align-items: center;
    gap: inherit;
    width: max-content;
  }
  .ink {
    display: inherit;
    align-items: inherit;
    gap: inherit;
  }
  .lines,
  .lines > .unit {
    width: auto;
  }
  .lines > .unit {
    align-items: flex-start;
  }
</style>
