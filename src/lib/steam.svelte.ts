import { errorMessage, restartSteam } from "./api";
import { readFlag, writeFlag } from "./preferences";

/** Steam ne montre les images changées qu'après un redémarrage. */
class Steam {
  /** Des images ont changé depuis le dernier redémarrage demandé ici. */
  outdated = $state(readFlag("steam_outdated", false));
  restarting = $state(false);
  restarted = $state(false);
  #failure = $state.raw<unknown>();

  get error() {
    return this.#failure === undefined ? "" : errorMessage(this.#failure);
  }

  constructor() {
    localStorage.removeItem("steam_outdated");
  }

  /** L'app va redémarrer pour se mettre à jour : Steam, lui, restera à redémarrer. */
  remember() {
    writeFlag("steam_outdated", this.outdated);
  }

  /** À appeler quand une image vient de changer dans le dossier de Steam. */
  changed() {
    this.outdated = true;
    this.restarted = false;
    this.#failure = undefined;
  }

  async restart() {
    if (this.restarting) return;
    this.restarting = true;
    this.#failure = undefined;
    // Une image appliquée pendant le redémarrage peut arriver trop tard : elle en demandera un autre.
    this.outdated = false;
    try {
      await restartSteam();
      this.restarted = !this.outdated;
    } catch (e) {
      this.outdated = true;
      this.#failure = e;
    } finally {
      this.restarting = false;
    }
  }
}

export const steam = new Steam();
