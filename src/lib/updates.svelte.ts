import { checkUpdate, errorMessage, type Update } from "./api";

/** Nouvelle version de l'app. Partagé par l'annonce et les réglages. */
class Updates {
  available = $state.raw<Update>();
  /** L'annonce a été fermée. Elle reviendra au prochain lancement. */
  dismissed = $state(false);
  checking = $state(false);
  checked = $state(false);
  error = $state("");

  async check() {
    if (this.checking) return;
    this.checking = true;
    this.error = "";
    try {
      this.available = (await checkUpdate()) ?? undefined;
      this.checked = true;
    } catch (e) {
      this.error = errorMessage(e);
    } finally {
      this.checking = false;
    }
  }
}

export const updates = new Updates();
