<script lang="ts">
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import Morph from "./Morph.svelte";
  import { unsaved } from "./unsaved.svelte";
  import { updates } from "./updates.svelte";

  interface Props {
    /** Applique toutes les images choisies. Échoue si l'une d'elles ne passe pas. */
    onapply: () => Promise<void>;
    /** Absent dans les réglages, où il n'y a rien à fermer. */
    onclose?: () => void;
  }
  let { onapply, onclose }: Props = $props();

  const t = $derived(i18n.t.update);
  /** La version téléchargée peut ne plus être annoncée, après un échec au lancement. */
  const version = $derived(updates.available?.version ?? "");
  const size = $derived(updates.available?.size ?? 0);
  const megabytes = (bytes: number) => i18n.number(Math.round(bytes / 1024 / 1024));
  /** Ce qu'un redémarrage ferait perdre. */
  const lost = $derived([
    ...(unsaved.images.count ? [t.images(unsaved.images.count, unsaved.images.games)] : []),
    ...(unsaved.importing ? [i18n.t.quit.importing] : []),
    ...(unsaved.settings ? [i18n.t.quit.settings] : []),
  ]);
  const onlyImages = $derived(!!unsaved.images.count && !unsaved.importing && !unsaved.settings);

  let applying = $state(false);
  const busy = $derived(updates.stage === "restarting" || applying);
  async function applyThenRestart() {
    applying = true;
    try {
      await onapply();
      await updates.restart();
    } catch {
      // L'échec s'affiche à côté du jeu, et les images restent choisies.
    } finally {
      applying = false;
    }
  }
</script>

{#snippet title(text: string)}
  <div class="title">
    <h3>{#if updates.stage === "failed"}<Icon name="warning" />{/if}{text}</h3>
    {#if onclose}
      <button class="pill icon quiet" aria-label={i18n.t.close} title={i18n.t.close} onclick={onclose}><Icon name="close" /></button>
    {/if}
  </div>
{/snippet}

<div class="steps" role="status">
  {#if updates.stage === "loading"}
    <div class="title"><h3>{t.loading(version)}</h3></div>
    <progress max={size} value={updates.received} aria-label={t.loading(version)}></progress>
    <div class="line">
      <p>
        {t.progress(megabytes(updates.received), t.size(megabytes(size)))}
        {#if updates.remembered}<br />{t.remembered}{/if}
      </p>
      <button class="pill" onclick={() => updates.cancel()}><Icon name="close" />{i18n.t.cancel}</button>
    </div>
  {:else if updates.stage === "ready" || updates.stage === "restarting"}
    {@render title(t.ready(version))}
    {#each lost as text (text)}<p>{text}</p>{:else}{#if !busy}<p>{t.nextLaunch}</p>{/if}{/each}
    {#if onlyImages || applying}
      <div class="stack">
        <button class="pill primary" disabled={busy} aria-busy={busy} onclick={applyThenRestart}>
          <Icon name={busy ? "spinner" : "apply"} /><Morph text={busy ? t.restarting : t.applyFirst} hold={busy} />
        </button>
        <button class="pill danger" disabled={busy} onclick={() => updates.restart()}>
          <Icon name="refresh" />{t.restartAnyway}
        </button>
      </div>
    {:else}
      <div class="buttons">
        {#if onclose}<button class="pill" disabled={busy} onclick={onclose}><Icon name="clock" />{t.later}</button>{/if}
        <button class={["pill", lost.length ? "danger" : "primary"]} disabled={busy} aria-busy={busy} onclick={() => updates.restart()}>
          <Icon name={busy ? "spinner" : "refresh"} /><Morph text={busy ? t.restarting : lost.length ? t.restartAnyway : t.restart} hold={busy} />
        </button>
      </div>
    {/if}
  {:else if updates.stage === "failed"}
    {@render title(t.broken)}
    <p>{t.unchanged(updates.version)}</p>
    {#if updates.cause}<p>{updates.cause}</p>{/if}
    {#if updates.available}
      <div class="buttons">
        <button class="pill" onclick={() => updates.openSite()}><Icon name="external" />{t.openSite}</button>
        {#if updates.available.writable}
          <button class="pill primary" onclick={() => updates.install()}><Icon name="refresh" />{i18n.t.retry}</button>
        {/if}
      </div>
    {/if}
  {:else if updates.stage === "opened"}
    {@render title(t.siteOpened)}
    <p>
      {t.help}
      {#if updates.remembered}<br />{t.remembered}{/if}
    </p>
  {/if}
</div>

<style>
  .steps {
    display: grid;
    gap: 12px;
    width: 100%;
  }
  .title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 24px;
  }
  .title .pill {
    margin: -10px -12px -10px 0;
  }
  .title h3 {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 16px;
    font-weight: 600;
  }
  .title h3:has(:global(svg)) {
    color: var(--danger);
  }
  p {
    color: var(--muted);
    font-size: 14px;
    font-variant-numeric: tabular-nums;
    text-wrap: pretty;
  }
  progress {
    appearance: none;
    width: 100%;
    height: 8px;
    border: 0;
    border-radius: 4px;
    background: var(--panel-edge);
    overflow: hidden;
  }
  progress::-webkit-progress-bar {
    background: var(--panel-edge);
  }
  progress::-webkit-progress-value {
    border-radius: 4px;
    background: var(--accent);
  }
  .line {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 10px;
    margin-top: 4px;
  }
  .stack {
    display: grid;
    gap: 10px;
    margin-top: 4px;
  }
</style>
