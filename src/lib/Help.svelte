<script lang="ts">
  import Dropdown from "./Dropdown.svelte";
  import LinkedText from "./LinkedText.svelte";

  let { label, text }: { label: string; text: string } = $props();
</script>

<Dropdown class="help" aria-label={label} title={label}>
  {#snippet trigger()}?{/snippet}
  <p><LinkedText {text} /></p>
</Dropdown>

<style>
  p {
    padding: 12px 16px;
    font-size: 14px;
    white-space: nowrap;
  }
</style>
