/** En dessous, c'est un clic dont la souris a un peu bougé. */
const THRESHOLD = 6;
/** Temps, en ms, que met la liste à ralentir quand on la lâche en mouvement. */
const SLOWDOWN = 250;

/**
 * Fait défiler une liste horizontale en la tirant à la souris. Un glissé n'ouvre pas l'élément sous la
 * souris. Au doigt, le défilement existe déjà.
 */
export function dragScroll(list: HTMLElement) {
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  let grab: { x: number; scroll: number } | undefined;
  let dragged = false;
  /** Dernier mouvement et vitesse, en pixels par ms. */
  let last = { x: 0, time: 0 };
  let speed = 0;
  let frame = 0;

  function glide() {
    let position = list.scrollLeft;
    let before = performance.now();
    const step = (now: number) => {
      const elapsed = Math.max(0, now - before);
      before = now;
      position += speed * elapsed;
      speed *= Math.exp(-elapsed / SLOWDOWN);
      list.scrollLeft = position;
      if (Math.abs(speed) > 0.02) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
  }

  function down(event: PointerEvent) {
    cancelAnimationFrame(frame);
    dragged = false;
    speed = 0;
    grab = undefined;
    const onScrollbar = event.target === list && event.clientY >= list.getBoundingClientRect().top + list.clientHeight;
    if (event.pointerType !== "mouse" || event.button !== 0 || onScrollbar) return;
    grab = { x: event.clientX, scroll: list.scrollLeft };
    last = { x: event.clientX, time: event.timeStamp };
  }

  function move(event: PointerEvent) {
    if (!grab) return;
    // Le bouton a été relâché hors de la liste, avant que le glissé commence.
    if (!(event.buttons & 1)) return void (grab = undefined);
    if (!dragged) {
      if (Math.abs(event.clientX - grab.x) < THRESHOLD || list.scrollWidth <= list.clientWidth) return;
      dragged = true;
      // Le défilement part d'ici, sinon la liste ferait un petit saut.
      grab.x = event.clientX;
      list.setPointerCapture(event.pointerId);
      list.style.cursor = "grabbing";
    }
    list.scrollLeft = grab.scroll + grab.x - event.clientX;
    const elapsed = event.timeStamp - last.time;
    if (elapsed > 0) speed = 0.6 * ((last.x - event.clientX) / elapsed) + 0.4 * speed;
    last = { x: event.clientX, time: event.timeStamp };
  }

  function up(event: PointerEvent) {
    // La souris s'est arrêtée avant de lâcher : la liste reste où elle est.
    if (grab && dragged && !still.matches && event.timeStamp - last.time < 60) glide();
    grab = undefined;
  }

  function release() {
    grab = undefined;
    list.style.cursor = "";
  }

  /** `detail` vaut 0 pour un clic fait au clavier. */
  function click(event: MouseEvent) {
    if (dragged && event.detail) event.stopPropagation();
    dragged = false;
  }

  const stop = () => cancelAnimationFrame(frame);

  list.addEventListener("pointerdown", down);
  list.addEventListener("pointermove", move);
  list.addEventListener("pointerup", up);
  list.addEventListener("lostpointercapture", release);
  list.addEventListener("click", click, { capture: true });
  list.addEventListener("wheel", stop, { passive: true });
  // La liste disparaît avec ses écouteurs : seul le mouvement en cours est à arrêter.
  return stop;
}
