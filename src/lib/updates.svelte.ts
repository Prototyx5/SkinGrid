import { checkUpdate, errorMessage, type Update } from "./api";

/** Nouvelle version de l'app. Partagé par l'annonce et les réglages. */
class Updates {
  available = $state.raw<Update>();
  /** L'annonce a été fermée. Elle reviendra au prochain lancement. */
  dismissed = $state(false);
  checking = $state(false);
  checked = $state(false);
  #failure = $state.raw<unknown>();

  /** Traduit au moment de l'afficher : la recherche commence avant que la langue soit connue. */
  get error() {
    return this.#failure === undefined ? "" : errorMessage(this.#failure);
  }

  async check() {
    if (this.checking) return;
    this.checking = true;
    this.#failure = undefined;
    try {
      this.available = (await checkUpdate()) ?? undefined;
      this.checked = true;
    } catch (e) {
      this.#failure = e;
    } finally {
      this.checking = false;
    }
  }
}

export const updates = new Updates();
