interface Glyph {
  char: string;
  x: number;
  y: number;
  height: number;
  opacity: number;
  el?: HTMLElement;
}

/** Lettres communes aux deux textes, dans le même ordre : les plus longs morceaux d'abord. */
function align(a: string[], b: string[], least: number): [number, number][] {
  const find = (a0: number, a1: number, b0: number, b1: number): [number, number][] => {
    let size = 0, x = 0, y = 0;
    for (let i = a0; i < a1; i++)
      for (let j = b0; j < b1; j++) {
        let n = 0;
        while (i + n < a1 && j + n < b1 && a[i + n] === b[j + n]) n++;
        if (n > size) [size, x, y] = [n, i, j];
      }
    if (size < least) return [];
    // Deux lettres communes au milieu d'un texte resteraient seules à l'écran.
    const edge = (!x && !y) || (x + size === a.length && y + size === b.length);
    if (!edge && a.slice(x, x + size).join("").trim().length < 3) return [];
    return [...find(a0, x, b0, y), ...Array.from({ length: size }, (_, k): [number, number] => [x + k, y + k]), ...find(x + size, a1, y + size, b1)];
  };
  return find(0, a.length, 0, b.length);
}

/** Durées, en millisecondes : lettres gardées, lettres qui partent, lettres qui arrivent, et attente avant celles-ci. */
export const MOVE = 850, OUT = 320, IN = 420, WAIT = 230;
export const GLIDE = "cubic-bezier(0.45, 0, 0.2, 1)";
export const reduced = matchMedia("(prefers-reduced-motion: reduce)");

/** Un texte qui se transforme en un autre. Le vrai texte reste dans la page pour les lecteurs d'écran. */
export class MorphText {
  #real = document.createElement("span");
  #fly?: HTMLElement;
  #live: Glyph[] = [];
  #run = 0;
  #animations: Animation[] = [];
  #next?: string;
  text: string | undefined;

  /**
   * `lines` : le texte peut passer à la ligne, sa largeur ne s'anime pas.
   * `wait` : un changement attend la fin du précédent. Un compteur rapide resterait sinon illisible.
   */
  constructor(
    private root: HTMLElement,
    private lines: boolean,
    private wait: boolean,
  ) {
    root.append(this.#real);
  }

  /** Place de chaque lettre, mesurée sur le vrai texte : l'espacement entre lettres est gardé. */
  #measure(): Glyph[] {
    const node = this.#real.firstChild;
    if (!node) return [];
    const box = this.root.getBoundingClientRect(), range = document.createRange();
    let at = 0;
    return [...node.textContent!].flatMap((char) => {
      range.setStart(node, at);
      range.setEnd(node, (at += char.length));
      const rect = range.getClientRects()[0];
      return rect ? [{ char, x: rect.left - box.left, y: rect.top - box.top, height: rect.height, opacity: 1 }] : [];
    });
  }

  /** Lettres telles qu'on les voit : un changement peut en interrompre un autre. */
  #seen(): Glyph[] {
    if (!this.#fly) return this.#measure();
    const box = this.root.getBoundingClientRect();
    return this.#live.map((glyph) => {
      const rect = glyph.el!.getBoundingClientRect();
      return { ...glyph, x: rect.left - box.left, y: rect.top - box.top, opacity: +getComputedStyle(glyph.el!).opacity };
    });
  }

  stop() {
    this.#run++;
    this.#animations.forEach((animation) => animation.cancel());
    this.#animations = [];
    this.#fly?.remove();
    this.#fly = undefined;
    this.#live = [];
    this.#real.style.opacity = "";
  }

  set(next: string) {
    this.#next = this.wait && this.#fly ? next : undefined;
    if (this.#next !== undefined) return;
    if (next === this.text) return;
    const first = this.text === undefined;
    if (first || reduced.matches || !this.root.isConnected) {
      this.stop();
      this.#real.textContent = this.text = next;
      return;
    }
    const old = this.#seen();
    const oldWidth = this.root.getBoundingClientRect().width;
    this.stop();
    this.#real.textContent = this.text = next;
    const glyphs = this.#measure();
    const width = this.root.getBoundingClientRect().width;

    const a = old.map(({ char }) => char), b = glyphs.map(({ char }) => char);
    const pairs = align(a, b, 2);
    const from = new Map(pairs.map(([i, j]) => [j, i])), to = new Map(pairs);
    const play = (el: HTMLElement, frames: Keyframe[], duration: number, delay = 0, easing = GLIDE) => {
      const animation = el.animate(frames, { duration, delay, easing, fill: "both" });
      this.#animations.push(animation);
      return animation;
    };
    /** Une lettre qui part ou arrive suit la lettre gardée la plus proche. */
    const drift = (at: number, side: 0 | 1) => {
      const near = pairs.reduce<[number, number] | undefined>((best, pair) => (!best || Math.abs(pair[side] - at) < Math.abs(best[side] - at) ? pair : best), undefined);
      return near && old[near[0]].y === glyphs[near[1]].y ? glyphs[near[1]].x - old[near[0]].x : 0;
    };

    const fly = document.createElement("span");
    fly.className = "fly";
    fly.ariaHidden = "true";
    const put = (glyph: Glyph) => {
      const el = document.createElement("span");
      el.textContent = glyph.char;
      el.style.cssText = `left:${glyph.x}px;top:${glyph.y}px;line-height:${glyph.height}px`;
      fly.append(el);
      return el;
    };
    const live: Glyph[] = [];
    const digit = (char: string) => /\d/.test(char);

    const leaving = old.map((glyph, i) => ({ glyph, i })).filter(({ i, glyph }) => !to.has(i) && glyph.opacity > 0.05);
    for (const { glyph, i } of leaving) {
      const el = put(glyph), up = digit(glyph.char) ? glyph.height * 0.45 : 0;
      play(el, [
        { opacity: glyph.opacity, filter: "blur(0px)", transform: "none" },
        { opacity: 0, filter: "blur(2px)", transform: `translate(${drift(i, 0) * 0.35}px, ${-up}px)` },
      ], OUT, 0, "ease-out");
    }
    const entering = glyphs.map((_, j) => j).filter((j) => !from.has(j));
    // Rien ou presque à effacer d'abord : la suite arrive tout de suite.
    const pause = leaving.length > 1 ? WAIT : 0;
    const step = Math.min(26, 300 / Math.max(entering.length, 1));
    glyphs.forEach((glyph, j) => {
      const el = put(glyph), i = from.get(j);
      live.push({ ...glyph, el });
      if (i !== undefined) {
        const start = old[i];
        play(el, [{ transform: `translate(${start.x - glyph.x}px, ${start.y - glyph.y}px)`, opacity: start.opacity }, { transform: "none", opacity: 1 }], MOVE);
      } else {
        const down = digit(glyph.char) ? glyph.height * 0.45 : 0;
        play(el, [
          { opacity: 0, filter: "blur(2px)", transform: `translate(${-drift(j, 1) * 0.35}px, ${down}px)` },
          { opacity: 1, filter: "blur(0px)", transform: "none" },
        ], IN, pause + entering.indexOf(j) * step, "ease-out");
      }
    });
    this.#live = live;
    this.#fly = fly;
    this.#real.style.opacity = "0";
    this.root.append(fly);
    if (!this.lines && Math.abs(width - oldWidth) > 0.5) play(this.root, [{ width: `${oldWidth}px` }, { width: `${width}px` }], MOVE);
    const run = this.#run;
    Promise.all(this.#animations.map((animation) => animation.finished)).then(
      () => {
        if (run !== this.#run) return;
        this.stop();
        if (this.#next !== undefined) this.set(this.#next);
      },
      () => {},
    );
  }
}
