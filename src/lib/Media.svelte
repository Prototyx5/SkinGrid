<script lang="ts">
  import Blurred from "./Blurred.svelte";
  import { isBlurred, isVideo } from "./media";

  // Les vignettes des images animées peuvent être de petites vidéos.
  let { src, alt = "" }: { src: string; alt?: string } = $props();
</script>

{#if isBlurred(src)}
  <Blurred {src} {alt} />
{:else if isVideo(src)}
  <video {src} aria-label={alt || undefined} autoplay loop muted playsinline></video>
{:else}
  <img {src} {alt} loading="lazy" decoding="async" />
{/if}
