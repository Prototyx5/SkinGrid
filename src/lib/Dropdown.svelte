<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";

  interface Props extends Omit<HTMLButtonAttributes, "children"> {
    /** Contenu du bouton. */
    trigger: Snippet;
    /** Contenu du panneau. `close` le referme et rend le focus au bouton. */
    children: Snippet<[close: () => void]>;
    /** Côté du bouton sur lequel le panneau s'aligne. */
    side?: "left" | "right";
  }
  let { trigger, children, side = "right", ...rest }: Props = $props();

  const id = $props.id();
  let open = $state(false);
  let button: HTMLButtonElement;

  function close() {
    // Le contenu disparaît avec le panneau : sans cela, le focus serait perdu.
    button.focus();
    open = false;
  }

  function leave(event: FocusEvent & { currentTarget: HTMLElement }) {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) open = false;
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === "Escape" && open) close();
  }
</script>

<!-- tabindex : un clic sur un texte du panneau ne doit pas passer pour un départ. -->
<!-- svelte-ignore a11y_no_static_element_interactions (le clavier sert seulement à refermer le panneau) -->
<div class="dropdown" tabindex="-1" onfocusout={leave} onkeydown={keydown}>
  <button {...rest} bind:this={button} aria-expanded={open} aria-controls={id} onclick={() => (open = !open)}>
    {@render trigger()}
  </button>
  {#if open}<div class={["panel", side]} {id}>{@render children(close)}</div>{/if}
</div>

<style>
  .dropdown {
    position: relative;
    outline: 0;
  }
  .panel {
    position: absolute;
    top: calc(100% + 8px);
    z-index: 3;
    border: 1px solid #3a404c;
    border-radius: 14px;
    background: var(--panel);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  .left {
    left: 0;
  }
  .right {
    right: 0;
  }
</style>
