import { listen } from "@tauri-apps/api/event";
import { quit, setUnsaved } from "./api";

/** Ce qui serait perdu si l'app se fermait maintenant. Chaque écran y tient sa part à jour. */
class Unsaved {
  /** Images choisies, pas encore dans Steam. */
  images = $state.raw<{ count: number; games: string[] }>({ count: 0, games: [] });
  importing = $state(false);
  settings = $state(false);
  any = $derived(this.images.count > 0 || this.importing || this.settings);

  /** La personne a fermé la fenêtre alors qu'il reste quelque chose à perdre. */
  asking = $state(false);

  /** À appeler une fois au lancement. Sans rien à perdre, la fenêtre se ferme sans passer par ici. */
  watch() {
    $effect(() => {
      setUnsaved(this.any).catch(console.error);
    });
    $effect(() => {
      const stop = listen("close-asked", () => {
        // Le dernier changement a pu être enregistré pendant que la fenêtre se fermait.
        if (this.any) this.asking = true;
        else quit();
      });
      stop.catch(console.error);
      return () => stop.then((off) => off());
    });
  }
}

export const unsaved = new Unsaved();
