import { checkUpdate, errorMessage, type Update } from "./api";

/** Une réponse instantanée passerait pour un clic sans effet. */
const MIN_SEARCH = 700;
/** Temps pendant lequel le bouton annonce le résultat. */
const ANSWER = 4000;

/** Nouvelle version de l'app. Partagé par l'annonce et les réglages. */
class Updates {
  available = $state.raw<Update>();
  /** L'annonce a été fermée. Elle reviendra au prochain lancement. */
  dismissed = $state(false);
  checking = $state(false);
  /** Heure de la dernière recherche réussie. */
  checked = $state.raw<Date>();
  /** Une recherche demandée par la personne vient de réussir. */
  answered = $state(false);
  #failure = $state.raw<unknown>();
  #asked = false;
  #timer: ReturnType<typeof setTimeout> | undefined;

  /** Traduit au moment de l'afficher : la recherche commence avant que la langue soit connue. */
  get error() {
    return this.#failure === undefined ? "" : errorMessage(this.#failure);
  }

  /** La personne a cliqué. La recherche du lancement, si elle est en cours, répond aussi pour elle. */
  search() {
    this.#asked = true;
    return this.check();
  }

  async check() {
    if (this.checking) return;
    clearTimeout(this.#timer);
    this.answered = false;
    this.checking = true;
    this.#failure = undefined;
    const pause = this.#asked && new Promise((done) => setTimeout(done, MIN_SEARCH));
    let available: Update | undefined;
    let failure: unknown;
    try {
      available = (await checkUpdate()) ?? undefined;
    } catch (e) {
      failure = e;
    }
    await pause;
    this.checking = false;
    this.#failure = failure;
    if (failure === undefined) {
      this.available = available;
      this.checked = new Date();
      this.answered = this.#asked;
      this.#timer = setTimeout(() => (this.answered = false), ANSWER);
    }
    this.#asked = false;
  }
}

export const updates = new Updates();
