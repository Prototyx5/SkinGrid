<script lang="ts">
  interface Props {
    checked: boolean;
    label: string;
    disabled?: boolean;
  }
  let { checked = $bindable(), label, disabled }: Props = $props();
</script>

<label><input type="checkbox" role="switch" bind:checked {disabled} />{label}</label>

<style>
  label {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    font-size: 14px;
    white-space: nowrap;
    cursor: pointer;
  }
  input {
    appearance: none;
    flex: none;
    width: 40px;
    height: 22px;
    margin: 0;
    padding: 2px;
    border-radius: 11px;
    background: rgb(140 148 164 / 0.6);
    cursor: pointer;
    transition: background 0.15s;
  }
  input::before {
    content: "";
    display: block;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #fff;
    transition: translate 0.15s;
  }
  input:checked {
    background: var(--accent);
  }
  input:checked::before {
    translate: 18px;
  }
</style>
