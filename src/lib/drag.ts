/** En dessous, c'est un clic dont la souris a un peu bougé. */
const THRESHOLD = 6;
/** Temps, en ms, que met une liste à ralentir quand on la lâche en mouvement. */
const SLOWDOWN = 250;

/** Appuis déjà pris par une zone placée dans une autre : les deux ne bougent pas ensemble. */
const taken = new WeakSet<Event>();

interface Drag {
  axis: "x" | "y";
  /** Faux si un glissé ne peut pas partir d'ici. */
  accepts?: (target: Element) => boolean;
  /** Appelé à chaque appui, avant de savoir si c'est un clic ou un glissé. */
  ondown?: () => void;
  onstart?: () => void;
  /** Distance parcourue depuis le début du glissé. */
  onmove: (distance: number) => void;
  /** Vitesse en pixels par ms. Zéro si la souris s'est arrêtée avant de lâcher. */
  onend: (speed: number) => void;
}

/**
 * Suit un glissé fait à la souris. Un glissé ne clique pas sur ce qui se trouve sous la souris.
 * Au doigt, le défilement existe déjà.
 */
export function drag(node: HTMLElement, { axis, accepts, ondown, onstart, onmove, onend }: Drag) {
  const at = (event: PointerEvent) => (axis === "x" ? event.clientX : event.clientY);
  let from: number | undefined;
  let dragged = false;
  let last = { at: 0, time: 0 };
  let speed = 0;

  function onScrollbar(event: PointerEvent) {
    if (event.target !== node) return false;
    const { left, top } = node.getBoundingClientRect();
    return (
      event.clientX >= left + node.clientLeft + node.clientWidth || event.clientY >= top + node.clientTop + node.clientHeight
    );
  }

  function down(event: PointerEvent) {
    from = undefined;
    dragged = false;
    speed = 0;
    ondown?.();
    if (taken.has(event) || event.pointerType !== "mouse" || event.button !== 0) return;
    const target = event.target as Element;
    if (onScrollbar(event) || target.closest("input, select")) return void taken.add(event);
    if (accepts && !accepts(target)) return;
    taken.add(event);
    from = at(event);
    last = { at: from, time: event.timeStamp };
  }

  function move(event: PointerEvent) {
    if (from === undefined) return;
    // Le bouton a été relâché ailleurs, avant que le glissé commence.
    if (!(event.buttons & 1)) return void (from = undefined);
    if (!dragged) {
      if (Math.abs(at(event) - from) < THRESHOLD) return;
      dragged = true;
      // Le mouvement part d'ici, sinon il commencerait par un petit saut.
      from = at(event);
      node.setPointerCapture(event.pointerId);
      node.style.cursor = "grabbing";
      onstart?.();
    }
    const elapsed = event.timeStamp - last.time;
    if (elapsed > 0) speed = 0.6 * ((at(event) - last.at) / elapsed) + 0.4 * speed;
    last = { at: at(event), time: event.timeStamp };
    onmove(at(event) - from);
  }

  /** La souris est relâchée, ou Windows a interrompu le glissé. */
  function end(event: PointerEvent) {
    if (from === undefined) return;
    from = undefined;
    node.style.cursor = "";
    if (dragged) onend(event.type === "pointerup" && event.timeStamp - last.time < 60 ? speed : 0);
  }

  /** `detail` vaut 0 pour un clic fait au clavier. */
  function click(event: MouseEvent) {
    if (dragged && event.detail) event.stopPropagation();
    dragged = false;
  }

  node.addEventListener("pointerdown", down);
  node.addEventListener("pointermove", move);
  node.addEventListener("pointerup", end);
  node.addEventListener("lostpointercapture", end);
  node.addEventListener("click", click, { capture: true });
}

/** Fait défiler une liste en la tirant à la souris. Lâchée en mouvement, elle ralentit toute seule. */
export const dragScroll = (axis: "x" | "y") => (list: HTMLElement) => {
  const side = axis === "x" ? "scrollLeft" : "scrollTop";
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  let start = 0;
  let frame = 0;
  const stop = () => cancelAnimationFrame(frame);

  function glide(speed: number) {
    let position = list[side];
    let before = performance.now();
    let reached = position;
    const step = (now: number) => {
      // Le bout de la liste, la molette ou un changement de contenu arrêtent le mouvement.
      if (Math.abs(list[side] - reached) > 1) return;
      const elapsed = Math.max(0, now - before);
      before = now;
      position += speed * elapsed;
      speed *= Math.exp(-elapsed / SLOWDOWN);
      list[side] = position;
      reached = list[side];
      if (Math.abs(speed) > 0.02 && Math.abs(reached - position) <= 1) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
  }

  drag(list, {
    axis,
    accepts: () => (axis === "x" ? list.scrollWidth > list.clientWidth : list.scrollHeight > list.clientHeight),
    ondown: stop,
    onstart: () => (start = list[side]),
    onmove: (distance) => (list[side] = start - distance),
    onend: (speed) => speed && !still.matches && glide(-speed),
  });
  // La liste disparaît avec ses écouteurs : seul le mouvement en cours est à arrêter.
  return stop;
};
