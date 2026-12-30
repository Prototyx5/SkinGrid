<script lang="ts">
  import { openLink, openSavedFolder, openSteamFolder } from "./api";
  import { i18n } from "./i18n/index.svelte";
  import Icon from "./Icon.svelte";

  /** Texte où `[mots](adresse)` devient un lien. `folder:steam` et `folder:saved` ouvrent un dossier. */
  let { text }: { text: string } = $props();

  const LINK = /\[(.+?)\]\(((?:https|folder):[^)]+)\)/g;
  const parts = $derived.by(() => {
    const parts: { text: string; url?: string }[] = [];
    let end = 0;
    for (const match of text.matchAll(LINK)) {
      parts.push({ text: text.slice(end, match.index) }, { text: match[1], url: match[2] });
      end = match.index + match[0].length;
    }
    return [...parts, { text: text.slice(end) }];
  });

  /** Début du dernier mot, que l'icône suit à la ligne. Une adresse seule peut se couper n'importe où. */
  const lastWord = (text: string) => text.lastIndexOf(" ") + 1;

  let failed = $state<string>();

  async function open(event: MouseEvent, { url, text }: { url?: string; text: string }) {
    // La page s'ouvre dans le navigateur, pas dans la fenêtre de l'app.
    event.preventDefault();
    failed = undefined;
    try {
      if (url === "folder:steam") await openSteamFolder();
      else if (url === "folder:saved") await openSavedFolder();
      else await openLink(url!);
    } catch {
      failed = url?.startsWith("folder:") ? text : url;
    }
  }
</script>

{#each parts as part, index (index)}{#if part.url}<a href={part.url} onclick={(event) => open(event, part)}
      >{part.text.slice(0, lastWord(part.text))}<span class={{ whole: lastWord(part.text) }}
        >{part.text.slice(lastWord(part.text))}<Icon name={part.url.startsWith("folder:") ? "folder" : "external"} /></span
      ></a
    >{:else}{part.text}{/if}{/each}
{#if failed}<span role="alert">{i18n.t.linkFailed(failed)}</span>{/if}

<style>
  a {
    color: var(--link);
    text-underline-offset: 3px;
    overflow-wrap: anywhere;
  }
  .whole {
    white-space: nowrap;
  }
  a:hover {
    color: #fff;
  }
  a :global(svg) {
    --size: 14px;
    margin-inline: 3px 0;
    /* Le milieu du dessin tombe au milieu des lettres. */
    vertical-align: calc(0.35em - var(--size) / 2);
  }
</style>
