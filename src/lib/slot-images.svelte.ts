import { errorMessage, listImages, type Filters, type GridImage, type Slot } from "./api";

/** Images proposées pour un emplacement d'un jeu, chargées page par page. */
export class SlotImages {
  images = $state.raw<GridImage[]>([]);
  hasMore = $state(false);
  loading = $state(true);
  error = $state("");
  #next = 0;
  #filters?: Filters;
  // Une réponse qui arrive après un changement de filtre est ignorée.
  #request = 0;

  /** Vrai seulement une fois la réponse reçue. */
  empty = $derived(!this.loading && !this.error && !this.images.length);

  constructor(
    readonly appId: number,
    readonly slot: Slot,
  ) {}

  restart(filters: Filters) {
    this.#filters = filters;
    this.#next = 0;
    this.images = [];
    this.hasMore = false;
    return this.more();
  }

  /** Charge la page suivante, ou réessaie celle qui a échoué. */
  async more() {
    if (!this.#filters) return;
    const current = ++this.#request;
    this.loading = true;
    this.error = "";
    try {
      const result = await listImages(this.appId, this.slot, this.#filters, this.#next);
      if (current !== this.#request) return;
      const known = new Set(this.images.map((image) => image.id));
      this.images = [...this.images, ...result.images.filter((image) => !known.has(image.id))];
      this.hasMore = result.has_more;
      this.#next++;
    } catch (e) {
      if (current === this.#request) this.error = errorMessage(e);
    } finally {
      if (current === this.#request) this.loading = false;
    }
  }
}
