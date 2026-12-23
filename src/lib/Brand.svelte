<script lang="ts">
  import { getVersion } from "@tauri-apps/api/app";
</script>

<div>
  <strong>Steam Grid</strong>
  {#await getVersion() then version}<small>Version {version}</small>{/await}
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
