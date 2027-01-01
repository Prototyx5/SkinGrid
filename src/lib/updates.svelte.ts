import { getVersion } from "@tauri-apps/api/app";
import {
  cancelUpdate,
  checkUpdate,
  downloadUpdate,
  errorMessage,
  installUpdate,
  openLink,
  updateOutcome,
  type Update,
} from "./api";
import { readChoice, writeChoice } from "./preferences";
import { steam } from "./steam.svelte";
import { unsaved } from "./unsaved.svelte";

/** Une réponse instantanée passerait pour un clic sans effet. */
const MIN_SEARCH = 700;
/** Temps pendant lequel le bouton annonce le résultat. */
const ANSWER = 4000;

/** Qui fait la mise à jour : à demander chaque fois, l'app, ou la personne depuis GitHub. */
export const WAYS = ["ask", "app", "site"] as const;
export type Way = (typeof WAYS)[number];

/** Où en est la mise à jour. Sans étape, elle est seulement disponible. */
type Stage = "loading" | "ready" | "restarting" | "failed" | "opened";

/** Nouvelle version de l'app. Partagé par l'annonce et les réglages. */
class Updates {
  available = $state.raw<Update>();
  /** L'annonce a été fermée. Elle reviendra à l'étape suivante, ou au prochain lancement. */
  dismissed = $state(false);
  checking = $state(false);
  /** Heure de la dernière recherche réussie. */
  checked = $state.raw<Date>();
  /** Une recherche demandée par la personne vient de réussir. */
  answered = $state(false);
  #failure = $state.raw<unknown>();
  #asked = false;
  #timer: ReturnType<typeof setTimeout> | undefined;

  #way = $state(readChoice("update_way", WAYS));
  stage = $state<Stage>();
  /** Le téléchargement a commencé sans clic : il ne s'affiche que dans les réglages. */
  quiet = $state(false);
  /** Le choix vient d'être retenu. */
  remembered = $state(false);
  received = $state(0);
  #cause = $state.raw<unknown>();
  /** Version de l'app. */
  version = $state("");
  /** Cette version vient d'être installée. */
  installed = $state(false);

  /** L'annonce a quelque chose à dire. */
  get shown() {
    if (this.dismissed || (this.stage === "loading" && this.quiet)) return false;
    return !!(this.stage || this.available);
  }

  /** Traduit au moment de l'afficher : la recherche commence avant que la langue soit connue. */
  get error() {
    return this.#failure === undefined ? "" : errorMessage(this.#failure);
  }

  /** Ce qui a fait échouer la mise à jour, quand on le sait. */
  get cause() {
    return this.#cause === undefined ? "" : errorMessage(this.#cause);
  }

  get way() {
    return this.#way;
  }
  set way(way: Way) {
    this.#way = way;
    writeChoice("update_way", way);
    // Le choix change : ce que l'app avait commencé seule ne doit pas s'installer.
    if (way === "app") this.#loadQuietly();
    else if (this.quiet) this.cancel();
  }

  /** À appeler une fois au lancement. */
  async start() {
    try {
      this.version = await getVersion();
      const outcome = await updateOutcome();
      if (outcome === "failed") this.stage = "failed";
      // L'ancienne version n'a pas toujours pu être effacée : une seule annonce suffit.
      this.installed = outcome === "installed" && localStorage.getItem("installed_version") !== this.version;
      if (this.installed) localStorage.setItem("installed_version", this.version);
    } catch (e) {
      console.error(e);
    }
    await this.check();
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
    if (this.stage === "failed" && available) localStorage.setItem("broken_version", available.version);
    if (this.#way === "app") this.#loadQuietly();
  }

  #loadQuietly() {
    if (!this.available?.writable || (this.stage && this.stage !== "opened")) return;
    // Cette version ne s'est pas ouverte sur ce PC : la réinstaller seule tournerait en rond.
    if (localStorage.getItem("broken_version") === this.available.version) return;
    this.#load(true);
  }

  /** La personne laisse l'app se mettre à jour. Elle redémarre dès qu'elle est prête, si rien ne serait perdu. */
  async install(remember = false) {
    if (remember) this.#remember("app");
    if (await this.#load(false)) {
      if (unsaved.any) this.dismissed = false;
      else await this.restart();
    }
  }

  /** La personne remplace l'app elle-même. */
  async openSite(remember = false) {
    if (!this.available) return;
    if (remember) this.#remember("site");
    try {
      await openLink(this.available.url);
      this.stage = "opened";
    } catch (e) {
      this.#fail(e);
    }
  }

  #remember(way: Way) {
    this.#way = way;
    writeChoice("update_way", way);
    this.remembered = true;
  }

  async #load(quiet: boolean) {
    this.stage = "loading";
    this.quiet = quiet;
    this.received = 0;
    this.#cause = undefined;
    try {
      if (!(await downloadUpdate((received) => (this.received = received)))) return false;
      this.stage = "ready";
      if (quiet) this.dismissed = false;
      return true;
    } catch (e) {
      this.#fail(e);
      return false;
    }
  }

  cancel() {
    this.stage = undefined;
    this.quiet = false;
    this.remembered = false;
    cancelUpdate().catch(console.error);
  }

  async restart() {
    this.stage = "restarting";
    steam.remember();
    try {
      await installUpdate();
    } catch (e) {
      this.#fail(e);
    }
  }

  #fail(cause: unknown) {
    this.#cause = cause;
    this.stage = "failed";
    this.dismissed = false;
  }

  /** Ferme l'annonce. Une étape terminée laisse la place à la version disponible. */
  dismiss() {
    this.dismissed = true;
    this.remembered = false;
    if (this.stage === "opened" || this.stage === "failed") this.stage = undefined;
  }
}

export const updates = new Updates();
