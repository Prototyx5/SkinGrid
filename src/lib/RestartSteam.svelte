<script lang="ts">
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Morph from "./Morph.svelte";
  import { steam } from "./steam.svelte";

  const t = $derived(i18n.t.restart);
</script>

<!-- Absent tant qu'aucune image n'a changé : Steam est alors à jour. -->
{#if steam.outdated || steam.restarting}
  <button class="pill small" aria-disabled={steam.restarting} aria-busy={steam.restarting} onclick={() => steam.restart()}>
    <Icon name={steam.restarting ? "spinner" : "refresh"} /><Morph text={steam.restarting ? t.busy : t.action} hold={steam.restarting} />
  </button>
{:else if steam.restarted}
  <span role="status"><Icon name="check" />{t.done}</span>
{/if}
{#if steam.error}<span role="alert">{steam.error}</span>{/if}

<style>
  span {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  [role="status"] {
    color: var(--done);
  }
</style>
