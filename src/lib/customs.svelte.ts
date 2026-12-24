import { convertFileSrc } from "@tauri-apps/api/core";
import {
  customImages,
  errorMessage,
  getPreferences,
  keepImages,
  setKeepImages,
  SLOTS,
  takeOffImages,
  type CustomImage,
  type Place,
  type Slot,
} from "./api";

const key = (appId: number, slot: Slot) => `${appId} ${slot}`;

/** Images personnalisées présentes dans Steam, quel que soit l'outil qui les a posées. */
export class Customs {
  #images = $state.raw<ReadonlyMap<string, CustomImage>>(new Map());
  /** Dossier où Steam range ces images. */
  folder = $state("");
  error = $state("");
  keep = $state(false);
  keepError = $state("");
  /** Images que Steam avait perdues et que l'app vient de remettre. */
  putBack = $state.raw<Place[]>([]);

  get count() {
    return this.#images.size;
  }

  async #read() {
    try {
      const { folder, images } = await customImages();
      this.folder = folder;
      this.error = "";
      this.#images = new Map(images.map((image) => [key(image.app_id, image.slot), image]));
    } catch (e) {
      // Steam absent ou compte jamais utilisé ici : l'app montre les images d'origine.
      this.error = errorMessage(e);
      this.#images = new Map();
    }
  }

  /** Relit le dossier de Steam puis, si la personne l'a demandé, y remet les images perdues. */
  async load() {
    this.keep = (await getPreferences()).keep_images;
    await this.#read();
    if (!this.keep || this.error) return;
    try {
      const putBack = await keepImages();
      this.keepError = "";
      if (putBack.length) {
        this.putBack = putBack;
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
    } catch (e) {
      this.keepError = errorMessage(e);
    }
    await this.#read();
  }

  has = (appId: number, slot: Slot) => this.#images.has(key(appId, slot));
  changed = (appId: number) => SLOTS.some((slot) => this.has(appId, slot));
  restorable = (appId: number) => SLOTS.some((slot) => this.#images.get(key(appId, slot))?.restorable);

  url(appId: number, slot: Slot): string | undefined {
    const image = this.#images.get(key(appId, slot));
    return image && `${convertFileSrc("", "steam-image")}${appId}/${slot}?v=${image.modified}`;
  }
}
