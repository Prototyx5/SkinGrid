<script lang="ts">
  import Icon from "./Icon.svelte";

  // Sans image de profil, ou si elle ne se charge pas, une silhouette prend sa place.
  let { src }: { src?: string | null } = $props();
  let failed = $state<string>();
</script>

<span class="avatar">
  {#if src && failed !== src}
    <img {src} alt="" loading="lazy" decoding="async" draggable="false" onerror={() => (failed = src)} />
  {:else}
    <Icon name="user" />
  {/if}
</span>

<style>
  .avatar {
    --side: var(--avatar, 20px);
    flex: none;
    display: grid;
    place-items: center;
    width: var(--side);
    height: var(--side);
    overflow: hidden;
    border-radius: 50%;
    background: #3a404c;
    color: var(--muted);
  }
  img {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .avatar :global(svg) {
    --size: round(calc(var(--side) * 0.6), 2px);
  }
</style>
