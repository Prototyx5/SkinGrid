<script lang="ts">
  let { appId, name }: { appId: number; name: string } = $props();

  // Tous les jeux n'ont pas de jaquette verticale : on essaie ensuite la bannière, puis le nom.
  const sources = $derived(
    ["library_600x900.jpg", "header.jpg"].map(
      (file) => `https://shared.steamstatic.com/store_item_assets/steam/apps/${appId}/${file}`,
    ),
  );
  let attempt = $state(0);
</script>

<div class="cover">
  {#if attempt < sources.length}
    <img src={sources[attempt]} alt="" loading="lazy" decoding="async" onerror={() => attempt++} />
  {:else}
    <span aria-hidden="true">{name}</span>
  {/if}
</div>
