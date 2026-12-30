<script lang="ts">
  import { getName, getVersion } from "@tauri-apps/api/app";
  import icon from "../assets/icon.svg";
  import { i18n } from "./i18n/index.svelte";

  // Le nom et la version viennent de la configuration : aucun texte ne les répète.
  const info = Promise.all([getName(), getVersion()]);
</script>

<div class="brand">
  <img src={icon} alt="" width="40" height="40" />
  <div>
    {#await info then [name, version]}
      <strong>{name}</strong>
      <small>{i18n.t.version(version)}</small>
    {/await}
  </div>
</div>

<style>
  .brand {
    display: flex;
    align-items: center;
    gap: 12px;
    user-select: none;
    cursor: default;
  }
  .brand > div {
    display: grid;
    line-height: 1.25;
    text-align: left;
    white-space: nowrap;
  }
  strong {
    font-size: 17px;
  }
  small {
    font-size: 11px;
  }
</style>
