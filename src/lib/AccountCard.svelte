<script lang="ts">
  import { saveSetup, type Game, type Setup } from "./api";
  import EditCard from "./EditCard.svelte";
  import { i18n } from "./i18n/index.svelte";

  interface Props {
    setup: Setup;
    /** Nombre de jeux du compte, puis de ceux de la famille quand elle est connectée. */
    games: number;
    family?: number;
    dirty?: boolean;
    onsaved: (games: Game[]) => Promise<void>;
  }
  let { setup, games, family, dirty = $bindable(false), onsaved }: Props = $props();

  const t = $derived(i18n.t.connection);
  const known = $derived(setup.accounts.find((account) => account.steam_id === setup.steam_id));
  let editing = $state(false);
  let draft = $state<string>();
  const profile = $derived(draft ?? setup.steam_id ?? "");

  $effect(() => {
    dirty = profile !== (setup.steam_id ?? "");
  });
</script>

<EditCard
  icon="user"
  title={t.account}
  missing={!setup.steam_id}
  bind:editing
  help={t.accountDetail(!!known, games, family)}
  onsave={async () => {
    const result = await saveSetup(profile, "", "");
    draft = undefined;
    await onsaved(result);
  }}
  oncancel={() => (draft = undefined)}
>
  {#snippet value()}{known?.name ?? setup.steam_id}{/snippet}
  {#snippet fields()}
    {#if setup.accounts.length}
      <div class="row" role="group" aria-label={t.accounts}>
        {#each setup.accounts as account (account.steam_id)}
          <button
            class="pill"
            type="button"
            aria-pressed={profile === account.steam_id}
            onclick={() => (draft = account.steam_id)}>{account.name}</button
          >
        {/each}
      </div>
    {/if}
    <label>
      {t.accountHint}
      <input bind:value={() => profile, (value) => (draft = value)} required spellcheck="false" />
    </label>
  {/snippet}
</EditCard>

<style>
  label {
    display: grid;
    gap: 6px;
    font-size: 14px;
  }
</style>
