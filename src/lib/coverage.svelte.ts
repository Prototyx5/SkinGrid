import { errorMessage, gamesWithImages, type Filters } from "./api";

const BATCH = 25;
const WORKERS = 3;
const DAY = 24 * 60 * 60 * 1000;
/** Une image peut arriver à tout moment pour un jeu qui n'en a pas : on revérifie plus tôt. */
const KEEP_DAYS = { found: 30, missing: 7 };

type Saved = [appId: number, found: 0 | 1, day: number][];

const today = () => Math.floor(Date.now() / DAY);
const storageKey = (filters: Filters) => `games-with-images ${filters.nsfw_only} ${filters.animated}`;

function read(key: string): Saved {
  try {
    const saved: Saved = JSON.parse(localStorage.getItem(key) ?? "[]");
    return saved.filter(([, found, day]) => today() - day < (found ? KEEP_DAYS.found : KEEP_DAYS.missing));
  } catch {
    return [];
  }
}

/** Sait quels jeux ont des images sur SteamGridDB, en vérifiant peu à peu et en s'en souvenant. */
export class Coverage {
  #found = $state.raw<ReadonlySet<number>>(new Set());
  #known = $state.raw<ReadonlySet<number>>(new Set());
  remaining = $state(0);
  error = $state("");
  #run = 0;

  has = (appId: number) => this.#found.has(appId);
  /** Faux tant que la réponse de SteamGridDB pour ce jeu est attendue. */
  knows = (appId: number) => this.#known.has(appId) || !!this.error;

  stop() {
    this.#run++;
    this.remaining = 0;
    this.error = "";
  }

  async check(appIds: number[], filters: Filters) {
    this.stop();
    const run = this.#run;
    const key = storageKey(filters);
    const saved = new Map(read(key).map((entry) => [entry[0], entry]));
    const publish = () => {
      this.#found = new Set([...saved.values()].filter(([, found]) => found).map(([id]) => id));
      this.#known = new Set(saved.keys());
    };
    publish();

    const todo = appIds.filter((id) => !saved.has(id));
    this.remaining = todo.length;
    const work = async () => {
      while (todo.length && run === this.#run) {
        const batch = todo.splice(0, BATCH);
        const found = new Set(await gamesWithImages(batch, filters));
        for (const id of batch) saved.set(id, [id, found.has(id) ? 1 : 0, today()]);
        localStorage.setItem(key, JSON.stringify([...saved.values()]));
        if (run !== this.#run) return;
        publish();
        this.remaining -= batch.length;
      }
    };
    try {
      await Promise.all(Array.from({ length: WORKERS }, work));
    } catch (e) {
      if (run !== this.#run) return;
      this.stop();
      this.error = errorMessage(e);
    }
  }
}
