<script lang="ts">
  import { isVideo } from "./media";

  // Les vignettes des images animées peuvent être de petites vidéos.
  let { src, alt = "" }: { src: string; alt?: string } = $props();
</script>

{#if isVideo(src)}
  <video {src} aria-label={alt || undefined} autoplay loop muted playsinline></video>
{:else}
  <img {src} {alt} loading="lazy" decoding="async" />
{/if}
