<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    /** Ce que la personne peut vérifier. */
    hint?: string;
    /** Le conseil est un message d'erreur. */
    failed?: boolean;
    /** Faux quand la zone montre déjà une image : le texte suffit. */
    mascot?: boolean;
    /** Bouton qui sort de là. */
    children?: Snippet;
  }
  let { title, hint, failed = false, mascot = true, children }: Props = $props();
</script>

<!-- Remplit sa zone et s'y centre. Dans une zone basse, comme la petite liste, tout passe sur une ligne. -->
<div class={["zone", { mascot }]}>
  <div class="state">
    {#if mascot}
      <!-- La pile de jaquettes de l'icône, avec un visage triste. Il est percé : le fond se voit au travers. -->
      <svg viewBox="26 37 207 184" aria-hidden="true">
        <path class="third" d="M227.8 120L229 116.7L230.3 112.9L231.6 109L232.4 106.6L232.5 106.2L232.6 105.7L232.6 105.2L232.6 104.7L232.5 104.2L232.4 103.7L232.2 103.2L232 102.8L231.7 102.4L229.2 98.9L226.2 95.1L223.4 91.7L220.6 88.5L217.2 84.9L214.2 81.8L211.1 78.8L207.9 76L205.1 73.6L202.7 71.6L200.3 69.6L199.9 69.4L199.4 69.1L198.8 68.9L198.2 68.7L197.5 68.6L196.9 68.6L196.2 68.7L195.6 68.9L195 69.1L194.4 69.5L194 69.8L193.7 70.1L193.3 70.5L193 70.8L192.8 71.3L192.6 71.7L192.4 72.2L192.3 72.7L192.2 73.3L191.9 78.9L191.5 83.7L191.1 88.5L190.7 93.3L190.1 98.1L189.4 103.9L188.8 108.7L188.1 113.3L187.3 118L186.5 122.6L185.6 127.2L184.6 131.8L183.6 136.3L182.5 140.8L181.4 145.3L180.2 149.7L178.9 154.1L177.9 157.5L176.5 161.8L175.4 165L174.2 168.3L173 171.5L171.4 175.7L170.1 178.9L168.3 183.1L166.4 187.2L164.5 191.3L162.5 195.4L160.4 199.4L158.3 203.3L156 207.2L153.8 210.9L153.6 211.4L153.7 211.8L153.7 212.1L153.9 212.3L154.2 212.7L154.6 212.9L154.9 213L155.3 213L155.8 212.9L157.8 211.7L160.6 209.8L164.2 207.4L167.7 204.9L171.1 202.3L173.1 200.6L175.1 199L178.3 196.2L180.8 193.8L183.3 191.4L186.4 188.3L188.8 185.8L191.7 182.5L194 179.8L196.8 176.4L198.9 173.6L201.1 170.8L203.6 167.1L205.7 164.1L208.1 160.3L210 157.2L211.9 154L214.2 150L215.9 146.7L217.6 143.4L219.3 140L221.3 135.7L222.9 132.2L224.8 127.7L226.2 124.1z" />
        <path class="second" d="M128 44.5L128 218.7L128 219L128.1 219.3L128.3 219.6L128.5 219.8L128.7 220L128.9 220.1L129.2 220.2L129.5 220.2L129.9 220.2L130.3 220L130.6 219.7L130.9 219.3L132.9 216.8L135.3 213.4L137.2 210.8L139.5 207.3L142.3 202.8L145 198.3L147.6 193.7L149.1 190.9L150.5 188L152.8 183.3L155.1 178.4L157.2 173.5L159.2 168.6L161 163.5L162.8 158.4L164.5 153.3L165.5 150.1L166.4 147L167.8 141.7L169.5 135.3L170.9 128.8L172.3 122.2L173.5 115.6L174.6 108.9L175.5 102.2L176.4 95.3L176.8 90.8L177.3 86.1L177.7 81.5L178 76.9L178.3 72.2L178.5 67.5L178.7 62.8L178.8 58.8L178.8 58.1L178.7 57.6L178.5 57L178.2 56.4L178 56L177.6 55.4L177.2 55L176.8 54.6L176.2 54.3L174.3 53.3L169.9 51.2L165.9 49.4L161.9 47.8L157.9 46.3L153.9 44.9L149.8 43.5L145.6 42.4L142.6 41.6L139.1 40.7L134.8 39.8L133.8 39.6L133.3 39.5L132.7 39.5L132 39.6L131.4 39.8L130.9 40L130.3 40.3L129.8 40.7L129.5 41L129 41.5L128.6 42.2L128.3 42.9L128.1 43.7z" />
        <path fill-rule="evenodd" d="M26.7 64.9L26.7 191.1L26.8 192.3L26.9 193.5L27 194.2L27.3 195.4L27.7 196.6L28.1 197.7L28.6 198.8L28.9 199.4L29.5 200.5L30.2 201.5L31 202.5L31.4 203L32.2 203.9L32.7 204.3L33.6 205.1L34.6 205.9L35.6 206.6L36.2 206.9L37.3 207.5L37.8 207.8L39 208.2L40.1 208.6L41.3 208.9L42 209.1L43.2 209.3L106.5 217.7L107.2 217.7L108 217.6L108.6 217.4L109.3 217.1L110 216.7L110.5 216.2L111 215.7L111.4 215.1L111.6 214.6L111.8 214L112 213.3L112 212.7L112 43.3L112 42.6L111.8 42L111.6 41.4L111.3 40.8L111 40.3L110.4 39.7L109.9 39.2L109.3 38.9L108.8 38.6L108 38.4L107.2 38.3L106.3 38.4L43.2 46.7L42.6 46.8L41.3 47L40.1 47.4L39.5 47.6L38.4 48L37.8 48.2L36.7 48.8L36.2 49.1L35.1 49.8L34.1 50.5L33.6 50.9L32.7 51.7L31.8 52.6L31 53.5L30.2 54.5L29.9 55L29.5 55.5L28.9 56.6L28.4 57.7L27.9 58.9L27.5 60L27.3 60.6L27.2 61.2L26.9 62.5L26.8 63.7zM42.5 108a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM79.5 108a8.5 8.5 0 1 0 17 0a8.5 8.5 0 1 0 -17 0zM48.1 149.6A24.4 24.4 0 0 1 90.9 149.6A5 5 0 0 1 82.1 154.4A14.4 14.4 0 0 0 56.9 154.4A5 5 0 0 1 48.1 149.6z" />
      </svg>
    {/if}
    <div class="text" role="status">
      <p class="title">{title}</p>
      {#if hint}<p class="hint" role={failed ? "alert" : undefined}>{hint}</p>{/if}
    </div>
    {@render children?.()}
  </div>
</div>

<style>
  .zone {
    flex: 1;
    min-width: 0;
  }
  .mascot {
    container-type: size;
  }
  .state {
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 18px;
    text-align: center;
    animation: appear 0.28s ease-out;
  }
  svg {
    --height: 114px;
    flex: none;
    height: var(--height);
    /* La pile pèse à gauche de son cadre : décalée, elle paraît au milieu. */
    translate: 5%;
    overflow: visible;
    fill: rgb(226 232 244 / 0.26);
  }
  .second {
    opacity: 0.7;
  }
  .third {
    opacity: 0.42;
  }
  .text {
    min-width: 0;
    max-width: 100%;
    overflow-wrap: anywhere;
    text-wrap: balance;
  }
  .title {
    font-size: 18px;
    font-weight: 600;
  }
  .hint {
    margin-top: 4px;
    font-size: 14px;
  }
  .hint:not([role="alert"]) {
    color: var(--muted);
  }
  @container (height < 340px) {
    svg {
      --height: 95px;
    }
  }
  @container (height < 236px) {
    svg {
      --height: 72px;
    }
  }
  @container (height < 206px) {
    .state {
      flex-direction: row;
      gap: 24px;
      text-align: left;
    }
    .text {
      /* La petite liste est posée sur la bannière, parfois claire. */
      text-shadow: 0 1px 3px rgb(10 12 16 / 0.7);
    }
    .title {
      font-size: 16px;
    }
    .hint {
      margin-top: 2px;
    }
  }

  .second,
  .third {
    animation: unfold 0.45s 0.1s cubic-bezier(0.2, 0.8, 0.3, 1) backwards;
  }
  .second {
    --from: -46px;
  }
  .third {
    --from: -96px;
  }
  @keyframes appear {
    from {
      opacity: 0;
      translate: 0 6px;
    }
  }
  @keyframes unfold {
    from {
      opacity: 0;
      translate: var(--from);
    }
  }
</style>
