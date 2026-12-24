import { convertFileSrc } from "@tauri-apps/api/core";
import { customImages, type CustomImage, type Slot } from "./api";

/** Images personnalisées déjà présentes dans la bibliothèque Steam. */
export class Customs {
  #images = $state.raw(new Map<string, CustomImage>());

  async load() {
    try {
      const images = await customImages();
      this.#images = new Map(images.map((image) => [`${image.app_id} ${image.slot}`, image]));
    } catch {
      // Steam absent ou compte jamais utilisé ici : l'app montre les images d'origine.
      this.#images = new Map();
    }
  }

  url(appId: number, slot: Slot): string | undefined {
    const image = this.#images.get(`${appId} ${slot}`);
    return image && `${convertFileSrc(image.path)}?v=${image.modified}`;
  }

  restorable(appId: number): boolean {
    return (["portrait", "landscape", "hero"] as const).some(
      (slot) => this.#images.get(`${appId} ${slot}`)?.restorable,
    );
  }
}
