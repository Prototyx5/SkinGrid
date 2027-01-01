<script lang="ts">
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Switch from "./Switch.svelte";
  import UpdateSteps from "./UpdateSteps.svelte";
  import { updates } from "./updates.svelte";

  let { onapply }: { onapply: () => Promise<void> } = $props();

  const t = $derived(i18n.t.update);
  const update = $derived(updates.available);
  /** Le choix de passer par GitHub est retenu : il ne reste qu'à ouvrir la page. */
  const onlySite = $derived(updates.way === "site");
  let remember = $state(false);
</script>

{#if updates.stage}
  <section aria-label={t.title}><UpdateSteps {onapply} onclose={() => updates.dismiss()} /></section>
{:else if update}
  <section aria-label={t.title}>
    <div class="title">
      <h3 role="status">{t.available(update.version)}</h3>
      <button class="pill icon quiet" aria-label={i18n.t.close} title={i18n.t.close} onclick={() => updates.dismiss()}>
        <Icon name="close" />
      </button>
    </div>
    {#if onlySite}
      <div class="buttons">
        <button class="pill" onclick={() => updates.dismiss()}><Icon name="clock" />{t.later}</button>
        <button class="pill primary" onclick={() => updates.openSite()}><Icon name="external" />{t.openSite}</button>
      </div>
    {:else}
      <!-- Le bouton grisé garde son explication lisible. -->
      <button class="option" aria-disabled={!update.writable} onclick={() => update.writable && updates.install(remember)}>
        <Icon name="refresh" />
        <span>
          <strong>{t.install}</strong>
          <small>{update.writable ? t.installHelp(t.size(i18n.number(Math.round(update.size / 1024 / 1024)))) : t.locked}</small>
        </span>
        {#if update.writable}<Icon name="next" />{/if}
      </button>
      <button class="option" onclick={() => updates.openSite(remember && update.writable)}>
        <Icon name="external" />
        <span><strong>{t.site}</strong><small>{t.siteHelp}</small></span>
        <Icon name="next" />
      </button>
      {#if update.writable}<div class="remember"><Switch bind:checked={remember} label={t.remember} /></div>{/if}
    {/if}
  </section>
{/if}

<style>
  section {
    display: grid;
    gap: 12px;
    width: min(440px, calc(100vw - 64px));
    padding: 22px 24px;
    border: 1px solid #3a404c;
    border-radius: 16px;
    background: var(--panel);
    box-shadow: 0 16px 40px rgb(0 0 0 / 0.5);
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  .title .pill {
    margin: -10px -12px -10px 0;
  }
  h3 {
    font-size: 16px;
    font-weight: 600;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 4px;
  }
  .option {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 12px 16px;
    border: 1px solid rgb(255 255 255 / 0.35);
    border-radius: 14px;
    background: #1a1d24;
    text-align: left;
  }
  .option:hover {
    border-color: #fff;
  }
  .option[aria-disabled="true"] {
    border-style: dashed;
    border-color: rgb(255 255 255 / 0.35);
    background: none;
    color: var(--muted);
    cursor: default;
  }
  .option span {
    flex: 1;
    display: grid;
    gap: 2px;
  }
  .option strong {
    font-weight: 600;
  }
  .option small {
    font-size: 13px;
  }
  .remember {
    justify-self: start;
    margin-block: -4px -10px;
  }
</style>
