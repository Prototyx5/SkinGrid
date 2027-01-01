import { errorMessage, isSameAuthor, listImages, type Author, type Filters, type GridImage, type Slot, type Style } from "./api";

/** L'API ne sait pas trier : seul l'ordre du site arrive tout fait, les autres se calculent ici. */
export const SORTS = ["site", "newest", "largest"] as const;
export type Sort = (typeof SORTS)[number];

const compare: Record<Exclude<Sort, "site">, (a: GridImage, b: GridImage) => number> = {
  // SteamGridDB ne donne pas de date, mais numérote ses images dans l'ordre d'arrivée.
  newest: (a, b) => b.id - a.id,
  largest: (a, b) => b.width * b.height - a.width * a.height,
};

/** Images montrées à la fois. */
const STEP = 50;
/** Pages demandées ensemble quand il les faut toutes. */
const PARALLEL = 3;

/** Images proposées pour un emplacement d'un jeu, chargées page par page. */
export class SlotImages {
  /** Images reçues, dans l'ordre du site. */
  #received = $state.raw<GridImage[]>([]);
  #sort = $state<Sort>("site");
  #author = $state.raw<Author>();
  #limit = $state(STEP);
  #morePages = $state(false);
  loading = $state(true);
  error = $state("");
  #next = 0;
  #pages = 0;
  #wanted?: { filters: Filters; styles: Style[] };
  // Une réponse qui arrive après un changement de filtre est ignorée.
  #request = 0;

  #sorted = $derived(this.#sort === "site" ? this.#received : [...this.#received].sort(compare[this.#sort]));
  #kept = $derived.by(() => {
    const author = this.#author;
    return author ? this.#sorted.filter((image) => isSameAuthor(author, image.author)) : this.#sorted;
  });
  /** Un tri attend toutes les pages, sinon les images changeraient de place à chaque page reçue. */
  images = $derived.by(() => {
    if (this.#sort !== "site" && this.#morePages && !this.error) return [];
    return this.#author ? this.#kept : this.#kept.slice(0, this.#limit);
  });
  hasMore = $derived(!this.#author && (this.#kept.length > this.#limit || (this.#sort === "site" && this.#morePages)));
  /** Nombre d'images reçues, de l'auteur demandé s'il y en a un. */
  count = $derived(this.#kept.length);
  /** Vrai seulement une fois la réponse reçue. */
  empty = $derived(!this.loading && !this.error && !this.#kept.length);

  constructor(
    readonly appId: number,
    readonly slot: Slot,
  ) {}

  /** Repart de la première page, sauf si rien n'a changé pour cet emplacement. */
  show(filters: Filters, styles: Style[]) {
    const wanted = { filters, styles };
    if (JSON.stringify(wanted) === JSON.stringify(this.#wanted)) return;
    this.#wanted = wanted;
    this.#next = 0;
    this.#pages = 0;
    this.#limit = STEP;
    this.#received = [];
    this.#morePages = false;
    this.#load();
  }

  sortBy(sort: Sort) {
    if (sort === this.#sort) return;
    this.#sort = sort;
    this.#limit = STEP;
    this.#loadRest();
  }

  /** Ne garde que les images de cet auteur. L'API ne sait pas les demander : il faut toutes les pages. */
  by(author: Author | undefined) {
    this.#author = author;
    this.#loadRest();
  }

  get #needsAll() {
    return this.#sort !== "site" || !!this.#author;
  }

  #loadRest() {
    // Un chargement en cours continue de lui-même jusqu'à la dernière page.
    if (this.#needsAll && this.#morePages && !this.loading) this.#load();
  }

  /** Montre la suite, ou réessaie ce qui a échoué. */
  more() {
    if (this.error) return void this.#load();
    this.#limit += STEP;
    if (this.#morePages && !this.loading && this.#received.length < this.#limit) this.#load();
  }

  async #load() {
    if (!this.#wanted) return;
    const { filters, styles } = this.#wanted;
    const current = ++this.#request;
    this.loading = true;
    this.error = "";
    try {
      do {
        const count = this.#needsAll ? Math.max(1, Math.min(PARALLEL, this.#pages - this.#next)) : 1;
        const results = await Promise.all(
          Array.from({ length: count }, (_, i) => listImages(this.appId, this.slot, filters, styles, this.#next + i)),
        );
        if (current !== this.#request) return;
        const known = new Map(this.#received.map((image) => [image.id, image]));
        for (const image of results.flatMap(({ images }) => images)) if (!known.has(image.id)) known.set(image.id, image);
        this.#received = [...known.values()];
        this.#next += count;
        this.#pages = results[0].pages;
        this.#morePages = results[count - 1].has_more;
      } while (this.#needsAll && this.#morePages);
    } catch (e) {
      if (current === this.#request) this.error = errorMessage(e);
    } finally {
      if (current === this.#request) this.loading = false;
    }
  }
}
