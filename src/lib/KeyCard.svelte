<script lang="ts">
  import { cleanKey, saveSetup, type Game, type Setup } from "./api";
  import EditCard from "./EditCard.svelte";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";
  import KeyField from "./KeyField.svelte";
  import KeyGuide from "./KeyGuide.svelte";

  interface Props {
    kind: "steam" | "grid";
    setup: Setup;
    dirty?: boolean;
    onsaved: (games: Game[]) => Promise<void>;
  }
  let { kind, setup, dirty = $bindable(false), onsaved }: Props = $props();

  const t = $derived(i18n.t.connection);
  const saved = $derived(kind === "steam" ? setup.has_steam_key : setup.has_steamgriddb_key);
  let editing = $state(false);
  let guide = $state(false);
  let key = $state("");

  $effect(() => {
    dirty = !!key;
  });

  async function save() {
    const value = cleanKey(key);
    const result = await saveSetup(setup.steam_id ?? "", kind === "steam" ? value : "", kind === "grid" ? value : "");
    key = "";
    await onsaved(result);
  }

  function closeGuide(finished: boolean) {
    guide = false;
    if (finished) editing = true;
  }
</script>

<EditCard
  icon="key"
  title={kind === "steam" ? t.steamKey : t.gridKey}
  missing={!saved}
  bind:editing
  help={kind === "steam" ? t.steamKeyUse : t.gridKeyUse}
  onsave={save}
  oncancel={() => (key = "")}
>
  {#snippet value()}<span class="saved"><Icon name="check" />{t.saved}</span>{/snippet}
  {#snippet actions()}
    <button class="pill quiet" aria-haspopup="dialog" onclick={() => (guide = true)}>
      <Icon name="play" />{t.howTo}
    </button>
  {/snippet}
  {#snippet fields()}
    <KeyField
      {kind}
      label={t.newKey}
      help={kind === "steam" ? t.steamKeyHelp : t.gridKeyHelp}
      bind:value={key}
      saved={false}
      required
    />
  {/snippet}
</EditCard>
{#if guide}<KeyGuide {kind} onclose={closeGuide} />{/if}

<style>
  .saved {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--done);
    font-size: 14px;
  }
</style>
