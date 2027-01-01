<script lang="ts">
  /**
   * Image rendue méconnaissable. Le flou est fait une fois, sur une toute petite copie agrandie
   * ensuite : un filtre CSS coûterait à chaque défilement, et à chaque pas d'une image animée.
   */
  let { src, alt = "", onerror }: { src: string; alt?: string; onerror?: () => void } = $props();

  /** Plus grand côté de la copie, et force du flou, en pixels. */
  const SIZE = 64;
  const BLUR = 4;

  const paint = (src: string) => (canvas: HTMLCanvasElement) => {
    const image = new Image();
    let wanted = true;
    async function draw() {
      image.src = src;
      try {
        await image.decode();
      } catch {
        if (wanted) onerror?.();
        return;
      }
      // Une autre image a pris la place pendant le chargement.
      if (!wanted) return;
      const scale = SIZE / Math.max(image.naturalWidth, image.naturalHeight);
      const width = (canvas.width = Math.max(1, Math.round(image.naturalWidth * scale)));
      const height = (canvas.height = Math.max(1, Math.round(image.naturalHeight * scale)));
      const context = canvas.getContext("2d")!;
      context.filter = `blur(${BLUR}px)`;
      // L'image dépasse du cadre, sinon ses bords s'effacent dans le flou.
      const edge = 2 * BLUR;
      context.drawImage(image, -edge, -edge, width + 2 * edge, height + 2 * edge);
    }
    // Comme `loading="lazy"` : une longue liste ne charge que les images qu'on voit.
    const observer = new IntersectionObserver((entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer.disconnect();
      draw();
    });
    observer.observe(canvas);
    return () => {
      wanted = false;
      observer.disconnect();
    };
  };
</script>

<canvas width="1" height="1" role={alt ? "img" : undefined} aria-label={alt || undefined} {@attach paint(src)}></canvas>

<style>
  canvas {
    display: block;
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: inherit;
  }
</style>
