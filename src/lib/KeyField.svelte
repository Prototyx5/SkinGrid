<script lang="ts">
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import KeyGuide from "./KeyGuide.svelte";
  import LinkedText from "./LinkedText.svelte";

  interface Props {
    kind: "steam" | "grid";
    label: string;
    help: string;
    value: string;
    /** Une clé est déjà enregistrée : le champ peut rester vide. */
    saved: boolean;
    required?: boolean;
  }
  let { kind, label, help, value = $bindable(), saved, required }: Props = $props();

  const t = $derived(i18n.t);
  const id = $props.id();
  let input: HTMLInputElement;
  let visible = $state(false);
  let guide = $state(false);

  function closeGuide(finished: boolean) {
    guide = false;
    if (finished) input.focus();
  }
</script>

<div class="field">
  <div class="head">
    <label for={id}>{label}</label>
    <button
      class="help"
      type="button"
      aria-haspopup="dialog"
      aria-label={t.guide[kind].title}
      title={t.guide[kind].title}
      onclick={() => (guide = true)}>?</button
    >
  </div>
  <div class="input">
    <input
      {id}
      bind:this={input}
      bind:value
      type={visible ? "text" : "password"}
      {required}
      autocomplete="off"
      spellcheck="false"
      aria-describedby="{id}-help"
      placeholder={saved ? t.connection.saved : ""}
    />
    {#if value}
      <button
        type="button"
        aria-label={visible ? t.connection.hideKey : t.connection.showKey}
        title={visible ? t.connection.hideKey : t.connection.showKey}
        onclick={() => (visible = !visible)}><Icon name={visible ? "hide" : "show"} /></button
      >
    {/if}
  </div>
  <small id="{id}-help"><LinkedText text={help} /></small>
</div>

{#if guide}<KeyGuide {kind} onclose={closeGuide} />{/if}

<style>
  .field {
    display: grid;
    gap: 6px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    margin-bottom: 6px;
  }
  .input {
    position: relative;
    display: grid;
  }
  .input input {
    padding-right: 46px;
  }
  .input button {
    position: absolute;
    inset: 0 0 0 auto;
    width: 46px;
    display: grid;
    place-items: center;
    border-radius: 12px;
    color: var(--muted);
  }
  .input button:hover {
    color: #fff;
  }
</style>
