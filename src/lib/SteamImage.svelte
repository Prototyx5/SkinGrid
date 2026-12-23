<script lang="ts">
  import type { Snippet } from "svelte";

  // À placer dans un bloc {#key} si les sources peuvent changer.
  let { sources, missing }: { sources: AsyncGenerator<string>; missing?: Snippet } = $props();

  let src = $state<string>();
  let done = $state(false);

  async function next() {
    const result = await sources.next();
    if (result.done) done = true;
    else src = result.value;
  }
  next();
</script>

{#if done}
  {@render missing?.()}
{:else if src}
  <img {src} alt="" loading="lazy" decoding="async" onerror={next} />
{/if}
