import { convertFileSrc } from "@tauri-apps/api/core";
import {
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

import { steam } from "./steam.svelte";

const key = (appId: number, slot: Slot) => `${appId} ${slot}`;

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
  }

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

  url(appId: number, slot: Slot): string | undefined {
    const image = this.#images.get(key(appId, slot));
    return image && `${convertFileSrc("", "steam-image")}${appId}/${slot}?v=${image.modified}`;
  }
}
