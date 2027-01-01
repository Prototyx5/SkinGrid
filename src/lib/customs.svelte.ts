import { convertFileSrc } from "@tauri-apps/api/core";
import {
  checkNsfw,
  customImages,
  errorMessage,
  forgetLostIcons,
  getPreferences,
  keepImages,
  putIconsBack,
  removeImages,
  resetImages,
  setKeepImages,
  SLOTS,
  takeOffImages,
  undoRemoval,
  type CustomImage,
  type Place,
  type Removal,
  type Slot,
} from "./api";

import { BLUR } from "./media";
import { readFlag, writeFlag } from "./preferences";
import { steam } from "./steam.svelte";

const key = (appId: number, slot: Slot) => `${appId} ${slot}`;
const address = ({ app_id, slot, modified }: CustomImage) =>
  `${convertFileSrc("", "steam-image")}${app_id}/${slot}?v=${modified}`;

/** Images cherchées sur SteamGridDB en une fois, et recherches faites ensemble. */
const BATCH = 25;
const WORKERS = 3;

/** Images personnalisées présentes dans Steam, quel que soit l'outil qui les a posées. */
export class Customs {
  #images = $state.raw<ReadonlyMap<string, CustomImage>>(new Map());
  error = $state("");
  keep = $state(false);
  keepError = $state("");
  /** Images que Steam avait perdues et que l'app vient de remettre. */
  putBack = $state.raw<Place[]>([]);
  /** Jeux dont Steam a remis l'icône d'origine, sans que l'app y touche. */
  lostIcons = $state.raw<number[]>([]);
  /** Le dossier de Steam a été lu au moins une fois. */
  loaded = $state(false);

  /** Flouter dans l'app les images que SteamGridDB dit NSFW. */
  blur = $state(readFlag("blur_nsfw", false));
  /** Réponses de SteamGridDB depuis l'ouverture de l'app, par adresse d'image. */
  #checked = $state.raw<ReadonlyMap<string, boolean>>(new Map());
  /** Images dont on attend encore la réponse. */
  unchecked = $state(0);
  checkError = $state("");
  #check = 0;

  /** Dernier retrait, que la personne peut encore annuler. */
  removal = $state.raw<Removal & { game?: string; slots?: Slot[] }>();
  removalError = $state("");
  removing = $state(false);

  get images() {
    return [...this.#images.values()];
  }
  /** Nombre de jeux qui ont une image personnalisée. */
  get games() {
    return new Set(this.images.map((image) => image.app_id)).size;
  }

  /** Ce que la remise à zéro retirerait, et ce qu'elle laisserait. */
  summary = $derived.by(() => {
    const all = this.images;
    const images = all.filter((image) => !image.non_steam);
    return {
      total: images.length,
      games: new Set(images.map((image) => image.app_id)).size,
      slots: SLOTS.map((slot) => ({ slot, count: images.filter((image) => image.slot === slot).length })),
      fromElsewhere: images.filter((image) => !image.restorable).length,
      nonSteam: all.length - images.length,
    };
  });

  async #read() {
    try {
      const { images, lost_icons } = await customImages();
      this.lostIcons = lost_icons;
      this.error = "";
      this.#images = new Map(images.map((image) => [key(image.app_id, image.slot), image]));
    } catch (e) {
      // Steam absent ou compte jamais utilisé ici : l'app montre les images d'origine.
      this.error = errorMessage(e);
      this.#images = new Map();
      this.lostIcons = [];
    }
    this.loaded = true;
    this.checkNsfw();
  }

  #isNsfw = (image: CustomImage) => image.nsfw ?? this.#checked.get(address(image));
  /** Nombre d'images floutées. */
  blurred = $derived(this.blur ? this.images.filter(this.#isNsfw).length : 0);

  setBlur = (blur: boolean) => {
    this.blur = blur;
    writeFlag("blur_nsfw", blur);
    this.checkNsfw();
  };

  /**
   * L'app note si une image est NSFW quand elle la pose. Pour les autres (version plus ancienne,
   * autre outil), elle le demande à SteamGridDB, une seule fois et seulement si cela sert.
   */
  checkNsfw = async () => {
    const check = ++this.#check;
    this.checkError = "";
    // SteamGridDB ne connaît pas les jeux ajoutés à la main.
    const unknown = this.blur
      ? this.images.filter((image) => !image.non_steam && this.#isNsfw(image) === undefined)
      : [];
    this.unchecked = unknown.length;
    const batches = SLOTS.flatMap((slot) => {
      const images = unknown.filter((image) => image.slot === slot);
      return Array.from({ length: Math.ceil(images.length / BATCH) }, (_, i) => images.slice(i * BATCH, (i + 1) * BATCH));
    });
    const work = async () => {
      for (let batch = batches.shift(); batch && check === this.#check; batch = batches.shift()) {
        const found = new Set(await checkNsfw(batch[0].slot, batch));
        this.#checked = new Map([...this.#checked, ...batch.map((image) => [address(image), found.has(image.app_id)] as const)]);
        if (check === this.#check) this.unchecked -= batch.length;
      }
    };
    try {
      await Promise.all(Array.from({ length: WORKERS }, work));
    } catch (e) {
      if (check !== this.#check) return;
      this.#check++;
      this.unchecked = 0;
      this.checkError = errorMessage(e);
    }
  };

  /** Relit le dossier de Steam puis, si la personne l'a demandé, y remet les images perdues. */
  async load() {
    await this.#read();
    this.keep = (await getPreferences()).keep_images;
    if (!this.keep || this.error) return;
    try {
      const putBack = await keepImages();
      this.keepError = "";
      if (putBack.length) {
        this.putBack = putBack;
        steam.changed();
        await this.#read();
      }
    } catch (e) {
      this.keepError = errorMessage(e);
    }
  }

  async setKeep(keep: boolean) {
    await setKeepImages(keep);
    this.keep = keep;
    this.keepError = "";
  }

  /** Retire les images que l'app vient de remettre : la personne n'en voulait plus. */
  async takeOff() {
    const places = this.putBack;
    this.putBack = [];
    try {
      await takeOffImages(places);
      steam.changed();
    } catch (e) {
      this.keepError = errorMessage(e);
    }
    await this.#read();
  }

  /** Remet les icônes que Steam a remplacées, ou les lui laisse. */
  async answerLostIcons(wanted: boolean) {
    this.lostIcons = [];
    try {
      if (wanted) {
        await putIconsBack();
        steam.changed();
      } else await forgetLostIcons();
    } catch (e) {
      this.removalError = errorMessage(e);
    }
    await this.#read();
  }

  async #change(action: () => Promise<typeof this.removal>) {
    if (this.removing) return;
    this.removing = true;
    this.removalError = "";
    try {
      this.removal = await action();
      steam.changed();
    } catch (e) {
      this.removalError = errorMessage(e);
    } finally {
      await this.#read();
      this.removing = false;
    }
  }

  /** Retire les images d'un jeu pour ces emplacements. */
  remove = (appId: number, game: string, slots: Slot[]) =>
    this.#change(async () => ({
      ...(await removeImages(slots.map((slot) => ({ app_id: appId, slot })))),
      game,
      slots,
    }));

  reset = () => this.#change(resetImages);

  undoRemoval = () =>
    this.#change(async () => {
      await undoRemoval();
      return undefined;
    });

  has = (appId: number, slot: Slot) => this.#images.has(key(appId, slot));
  /** Numéro SteamGridDB de l'image en place, même si l'app a été fermée depuis. */
  imageId = (appId: number, slot: Slot) => this.#images.get(key(appId, slot))?.image ?? undefined;
  changed = (appId: number) => SLOTS.some((slot) => this.has(appId, slot));
  slots = (appId: number) => SLOTS.filter((slot) => this.has(appId, slot));
  hadPrevious = (appId: number) => SLOTS.some((slot) => this.#images.get(key(appId, slot))?.had_previous);

  /** Adresse de l'image. Sa fin dit si elle doit être floutée : voir `isBlurred`. */
  url(appId: number, slot: Slot): string | undefined {
    const image = this.#images.get(key(appId, slot));
    return image && address(image) + (this.blur && this.#isNsfw(image) ? BLUR : "");
  }
}
