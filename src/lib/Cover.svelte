<script lang="ts">
  import { coverSources } from "./steam-images";
  import SteamImage from "./SteamImage.svelte";

  /** `custom` est l'image personnalisée déjà posée dans Steam. */
  interface Props {
    appId: number;
    name: string;
    custom?: string;
  }
  let { appId, name, custom }: Props = $props();
</script>

<span class="cover">
  {#key `${appId} ${custom}`}
    <SteamImage sources={coverSources(appId, custom)}>
      {#snippet missing()}<span class="name" aria-hidden="true">{name}</span>{/snippet}
    </SteamImage>
  {/key}
</span>

<style>
  .cover {
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 2 / 3;
    border-radius: inherit;
    overflow: hidden;
    background: #21252d;
  }
  .cover :global(img) {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .name {
    padding: 0.4em;
    text-align: center;
    font-size: 0.8em;
    color: var(--muted);
    overflow-wrap: anywhere;
  }
</style>
