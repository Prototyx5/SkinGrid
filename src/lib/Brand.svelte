<script lang="ts">
  import { getName, getVersion } from "@tauri-apps/api/app";
  import { i18n } from "./i18n/index.svelte";

  // Le nom et la version viennent de la configuration : aucun texte ne les répète.
  const info = Promise.all([getName(), getVersion()]);
</script>

<div>
  {#await info then [name, version]}
    <strong>{name}</strong>
    <small>{i18n.t.version(version)}</small>
  {/await}
</div>

<style>
  div {
    display: grid;
    line-height: 1.25;
    white-space: nowrap;
  }
  strong {
    font-size: 17px;
  }
  small {
    font-size: 11px;
  }
</style>
