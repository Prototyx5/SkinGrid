import { errorKind, errorMessage, familyLogOut, listFamily, type Game } from "./api";

/** Jeux partagés par la famille Steam et état de la connexion. */
export class Family {
  games = $state.raw<Game[]>();
  busy = $state(false);
  error = $state("");

  /** Sans `interactive`, l'app ne montre jamais la fenêtre de connexion d'elle-même. */
  async load(interactive = false) {
    if (this.busy) return;
    this.busy = true;
    this.error = "";
    try {
      this.games = await listFamily(interactive);
    } catch (e) {
      const kind = errorKind(e);
      if (kind === "login_required" || kind === "wrong_account") this.games = undefined;
      // Fermer la fenêtre ou ne s'être jamais connecté n'est pas une erreur à signaler.
      if (kind !== "login_cancelled" && (interactive || kind !== "login_required"))
        this.error = errorMessage(e);
    } finally {
      this.busy = false;
    }
  }

  async logOut() {
    this.busy = true;
    this.error = "";
    try {
      await familyLogOut();
      this.games = undefined;
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.busy = false;
    }
  }
}
