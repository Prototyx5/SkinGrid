<script lang="ts" module>
  export type Scene = "signIn" | "form" | "phone" | "create" | "copy" | "paste";
</script>

<script lang="ts">
  import { i18n } from "./i18n/index.svelte";

  /**
   * Petite animation d'une étape du guide, jouée une fois. Hors animation, chaque dessin montre son
   * état final : c'est ce qui reste à la fin, et avec `still` pour les mouvements réduits.
   */
  interface Props {
    scene: Scene;
    kind: "steam" | "grid";
    phase: "still" | "playing" | "paused" | "ended";
    onend: () => void;
  }
  let { scene, kind, phase, onend }: Props = $props();

  const t = $derived(i18n.t.guide.scene);
  const site = $derived(kind === "steam" ? "steamcommunity.com/dev/apikey" : "steamgriddb.com");
</script>

{#snippet browser(address: string)}
  <rect x="50" y="20" width="380" height="204" rx="12" fill="#1a1d24" stroke="#3a404c" />
  <circle cx="68" cy="38" r="4" fill="#4b5361" /><circle cx="82" cy="38" r="4" fill="#4b5361" />
  <circle cx="96" cy="38" r="4" fill="#4b5361" />
  <rect x="114" y="28" width="300" height="20" rx="10" fill="#0e1117" />
  <text x="126" y="42" class="small">{address}</text>
  <path d="M50 56h380" stroke="#3a404c" />
{/snippet}

{#snippet tick(x: number, y: number)}
  <g transform="translate({x} {y})">
    <circle r="13" fill="#7fdc9b" />
    <path d="M-5.5 0.5l4 4 7-8" class="line" stroke="#0a0c10" />
  </g>
{/snippet}

{#snippet button(x: number, y: number, width: number, label: string)}
  <g transform="translate({x} {y})">
    <rect x={-width / 2} y="-15" {width} height="30" rx="15" fill="#4f8cff" />
    <text y="4.5" class="label center" fill="#0a0c10">{label}</text>
  </g>
{/snippet}

{#snippet cursor()}
  <g class="cursor">
    <circle class="ring" r="13" />
    <path d="M0 0v19l5-4.6 3.4 7.6 3.6-1.7-3.4-7.4h6.8z" fill="#fff" stroke="#0a0c10" stroke-width="1.2" />
  </g>
{/snippet}

<svg viewBox="0 0 480 244" class={["animated", scene, phase]} aria-hidden="true">
  <!-- Durée de l'étape, comme sur une vidéo : la barre se remplit pendant l'animation. -->
  <rect x="16" y="5" width="448" height="4" rx="2" fill="#fff" opacity="0.25" />
  <rect x="16" y="5" width="448" height="4" rx="2" fill="#fff" class="progress" onanimationend={onend} />
  {#if scene === "signIn"}
    {@render browser(site)}
    <circle cx="240" cy="104" r="24" fill="#2b313d" />
    <circle cx="240" cy="98" r="7" fill="#8c94a4" /><path d="M227 115c2-9 24-9 26 0z" fill="#8c94a4" />
    <g class="before">{@render button(240, 164, 190, t.signIn)}</g>
    <g class="after">
      <text x="240" y="160" class="label center">{t.signedIn}</text>
      {@render tick(262, 86)}
    </g>
    {@render cursor()}
  {:else if scene === "form"}
    {@render browser(site)}
    <text x="90" y="84" class="small">{t.domain}</text>
    <rect x="90" y="92" width="300" height="28" rx="8" fill="#0e1117" stroke="#4b5361" />
    <g class="typed"><text x="102" y="111" class="label">localhost</text></g>
    <rect x="90" y="135" width="18" height="18" rx="4" fill="#0e1117" stroke="#8c94a4" />
    <path d="M94 144l3.6 3.6 6.4-7.4" class="line box" stroke="#7fdc9b" />
    <text x="118" y="149" class="small">{t.terms}</text>
    {@render button(150, 190, 120, t.register)}
    {@render cursor()}
  {:else if scene === "phone"}
    <rect x="170" y="18" width="140" height="250" rx="20" fill="#1a1d24" stroke="#4b5361" stroke-width="2" />
    <rect x="220" y="28" width="40" height="6" rx="3" fill="#4b5361" />
    <text x="240" y="54" class="label center">Steam</text>
    <g class="card">
      <rect x="182" y="72" width="116" height="106" rx="12" fill="#2b313d" />
      <text x="240" y="98" class="small center">{t.newKey}</text>
      <rect x="200" y="110" width="80" height="6" rx="3" fill="#4b5361" />
      <g class="before">{@render button(240, 148, 92, t.confirm)}</g>
      <g class="after">{@render tick(240, 148)}</g>
    </g>
    <g class="cursor"><circle class="ring" r="15" /><circle r="9" fill="#fff" fill-opacity="0.85" /></g>
  {:else if scene === "create"}
    {@render browser("steamgriddb.com/profile/preferences/api")}
    <rect x="66" y="72" width="84" height="8" rx="4" fill="#3a404c" />
    <rect x="66" y="96" width="70" height="8" rx="4" fill="#3a404c" />
    <rect class="after-first" x="60" y="112" width="96" height="26" rx="8" fill="#3a4a6b" />
    <text x="72" y="129" class="label">API</text>
    <rect x="66" y="150" width="78" height="8" rx="4" fill="#3a404c" />
    <path d="M170 56v168" stroke="#3a404c" />
    <g class="after-first">
      <text x="192" y="92" class="small">{t.gridKey}</text>
      <rect x="192" y="102" width="216" height="30" rx="8" fill="#0e1117" stroke="#4b5361" />
      <g class="after"><text x="204" y="122" class="label mono">3f9a c07e 51b2…</text></g>
      {@render button(256, 164, 128, t.create)}
    </g>
    {@render cursor()}
  {:else if scene === "copy"}
    {@render browser(kind === "steam" ? site : "steamgriddb.com/profile/preferences/api")}
    <text x="90" y="98" class="small">{kind === "steam" ? t.steamKey : t.gridKey}</text>
    <rect x="90" y="108" width="300" height="34" rx="8" fill="#0e1117" stroke="#4b5361" />
    <rect class="sweep" x="100" y="114" width="248" height="22" rx="4" fill="#4f8cff" fill-opacity="0.55" />
    <text x="104" y="130" class="label mono">3f9a c07e 51b2 8d64 e0…</text>
    <g class="after">
      <rect x="190" y="158" width="100" height="30" rx="15" fill="#7fdc9b" />
      <text x="240" y="177.5" class="label center" fill="#0a0c10">{t.copied}</text>
    </g>
    {@render cursor()}
  {:else}
    <rect x="70" y="26" width="340" height="192" rx="16" fill="#12151b" stroke="#3a404c" />
    <text x="96" y="62" class="title">SkinGrid</text>
    <text x="96" y="92" class="small">{kind === "steam" ? t.steamKey : t.gridKey}</text>
    <rect x="96" y="100" width="288" height="34" rx="10" fill="#1a1d24" stroke="#4f8cff" stroke-width="1.5" />
    <g class="after-first"><text x="110" y="123" class="title">••••••••••••••••</text></g>
    {@render button(166, 176, 140, i18n.t.connection.save)}
    <g class="after">{@render tick(364, 117)}</g>
    <g class="keys">
      <rect x="282" y="160" width="102" height="32" rx="8" fill="#2b313d" stroke="#8c94a4" />
      <text x="333" y="180.5" class="label center">Ctrl + V</text>
    </g>
    {@render cursor()}
  {/if}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
  }
  text {
    fill: var(--text);
    font-family: inherit;
  }
  text[fill] {
    fill: #0a0c10;
  }
  .small {
    font-size: 11.5px;
    fill: var(--muted);
  }
  .label {
    font-size: 13px;
    font-weight: 600;
  }
  .title {
    font-size: 16px;
    font-weight: 700;
  }
  .mono {
    font-family: Consolas, monospace;
    letter-spacing: 0.04em;
  }
  .center {
    text-anchor: middle;
  }
  .line {
    fill: none;
    stroke-width: 2.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Tous les mouvements partagent la même durée : ils s'arrêtent ensemble. */
  svg :is(.cursor, .ring, .before, .after, .after-first, .typed, .box, .card, .sweep, .keys, .progress) {
    /* Propriétés séparées : la compilation perd la durée d'un `animation` sans nom. */
    animation-duration: 5.5s;
    animation-timing-function: ease-in-out;
    animation-iteration-count: 1;
  }
  .paused :is(.cursor, .ring, .before, .after, .after-first, .typed, .box, .card, .sweep, .keys, .progress) {
    animation-play-state: paused !important;
  }
  .still :is(.cursor, .ring, .before, .after, .after-first, .typed, .box, .card, .sweep, .keys, .progress) {
    animation-name: none !important;
  }
  svg .progress {
    animation-name: progress;
    animation-timing-function: linear;
  }
  @keyframes progress {
    from { clip-path: inset(0 100% 0 0 round 2px); }
    to { clip-path: inset(0 0 0 0 round 2px); }
  }
  .ring {
    fill: none;
    stroke: #fff;
    stroke-width: 2;
    opacity: 0;
  }

  /* Un premier clic a lieu à 30 % de l'animation, le clic final à 62 %. */
  svg .before {
    opacity: 0;
    animation-name: before;
  }
  svg .after {
    animation-name: after;
  }
  svg .after-first {
    animation-name: after-first;
  }
  svg .ring {
    animation-name: ring;
  }
  @keyframes before {
    0%, 62% { opacity: 1; }
    66%, 100% { opacity: 0; }
  }
  @keyframes after {
    0%, 63% { opacity: 0; }
    68%, 100% { opacity: 1; }
  }
  @keyframes after-first {
    0%, 31% { opacity: 0; }
    36%, 100% { opacity: 1; }
  }
  @keyframes ring {
    0%, 60% { opacity: 0; scale: 0.4; }
    63% { opacity: 1; scale: 0.8; }
    70%, 100% { opacity: 0; scale: 1.6; }
  }
  @keyframes ring-twice {
    0%, 28% { opacity: 0; scale: 0.4; }
    31% { opacity: 1; scale: 0.8; }
    38% { opacity: 0; scale: 1.6; }
    39%, 60% { opacity: 0; scale: 0.4; }
    63% { opacity: 1; scale: 0.8; }
    70%, 100% { opacity: 0; scale: 1.6; }
  }

  .signIn .cursor {
    transform: translate(290px, 168px);
    animation-name: to-sign-in;
  }
  @keyframes to-sign-in {
    0%, 15% { transform: translate(390px, 206px); }
    52%, 100% { transform: translate(290px, 168px); }
  }

  .form .cursor {
    transform: translate(176px, 192px);
    animation-name: to-register;
  }
  .form .ring {
    animation-name: ring-form;
  }
  .form .typed {
    animation-name: typed;
    animation-timing-function: steps(9);
  }
  .form .box {
    animation-name: box;
  }
  @keyframes typed {
    0%, 6% { clip-path: inset(0 100% 0 0); }
    24%, 100% { clip-path: inset(0 0 0 0); }
  }
  @keyframes box {
    0%, 43% { opacity: 0; }
    46%, 100% { opacity: 1; }
  }
  @keyframes to-register {
    0%, 24% { transform: translate(300px, 110px); }
    40%, 48% { transform: translate(99px, 145px); }
    66%, 100% { transform: translate(176px, 192px); }
  }
  @keyframes ring-form {
    0%, 41% { opacity: 0; scale: 0.4; }
    44% { opacity: 1; scale: 0.8; }
    50% { opacity: 0; scale: 1.6; }
    51%, 69% { opacity: 0; scale: 0.4; }
    73% { opacity: 1; scale: 0.8; }
    80%, 100% { opacity: 0; scale: 1.6; }
  }

  .phone .cursor {
    transform: translate(240px, 152px);
    opacity: 0;
    animation-name: tap;
  }
  .phone .card {
    animation-name: card;
  }
  @keyframes card {
    0%, 8% { transform: translateY(-30px); opacity: 0; }
    20%, 100% { transform: none; opacity: 1; }
  }
  @keyframes tap {
    0%, 28% { transform: translate(300px, 230px); opacity: 0; }
    34% { opacity: 1; }
    54%, 64% { transform: translate(240px, 152px); opacity: 1; }
    72%, 100% { transform: translate(240px, 152px); opacity: 0; }
  }

  .create .cursor {
    transform: translate(290px, 168px);
    animation-name: to-create;
  }
  .create .ring,
  .paste .ring {
    animation-name: ring-twice;
  }
  @keyframes to-create {
    0%, 6% { transform: translate(330px, 206px); }
    26%, 36% { transform: translate(90px, 126px); }
    56%, 100% { transform: translate(290px, 168px); }
  }

  .copy .cursor {
    transform: translate(348px, 126px);
    animation-name: to-copy;
  }
  .copy .ring {
    animation-name: none;
  }
  .copy .sweep {
    transform-origin: 100px 0;
    animation-name: sweep;
  }
  @keyframes sweep {
    0%, 24% { transform: scaleX(0); }
    52%, 100% { transform: none; }
  }
  @keyframes to-copy {
    0%, 4% { transform: translate(300px, 200px); }
    20%, 24% { transform: translate(100px, 126px); }
    52%, 100% { transform: translate(348px, 126px); }
  }

  .paste .cursor {
    transform: translate(206px, 180px);
    animation-name: to-save;
  }
  .paste .keys {
    opacity: 0;
    animation-name: keys;
  }
  @keyframes keys {
    0%, 14% { opacity: 0; transform: none; }
    20%, 27% { opacity: 1; transform: none; }
    31% { opacity: 1; transform: translateY(3px); }
    36%, 40% { opacity: 1; transform: none; }
    46%, 100% { opacity: 0; transform: none; }
  }
  @keyframes to-save {
    0%, 4% { transform: translate(330px, 208px); }
    16%, 38% { transform: translate(210px, 120px); }
    56%, 100% { transform: translate(206px, 180px); }
  }
</style>
