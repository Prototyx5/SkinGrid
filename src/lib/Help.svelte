<script lang="ts">
  import LinkedText from "./LinkedText.svelte";

  let { label, text }: { label: string; text: string } = $props();
  let open = $state(false);

  function leave(event: FocusEvent & { currentTarget: HTMLElement }) {
    if (!event.currentTarget.contains(event.relatedTarget as Node | null)) open = false;
  }
</script>

<svelte:window onkeydown={(event) => event.key === "Escape" && (open = false)} />

<!-- tabindex : un clic sur le texte ne doit pas passer pour un départ. -->
<div class="about" tabindex="-1" onfocusout={leave}>
  <button class="help" aria-label={label} title={label} aria-expanded={open} onclick={() => (open = !open)}>?</button>
  {#if open}<p class="popup"><LinkedText {text} /></p>{/if}
</div>

<style>
  .about {
    position: relative;
    display: grid;
    outline: 0;
  }
  p {
    position: absolute;
    top: calc(100% + 10px);
    right: -8px;
    padding: 12px 16px;
    font-size: 14px;
    white-space: nowrap;
  }
</style>
