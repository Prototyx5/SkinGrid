import { invoke } from "@tauri-apps/api/core";
import { IMPORT, importedUrl, SLOTS, type GridImage, type Slot } from "./api";

/** Image choisie sur l'ordinateur, avant d'être placée. */
export interface Source {
  number: number;
  animated: boolean;
  mime: string;
  url: string;
  width: number;
  height: number;
  /** Une bonne partie du fond est transparente. */
  transparent: boolean;
}

/** Partie gardée, en pixels de l'image. Sa hauteur vient de la forme de l'emplacement. */
export interface Crop {
  x: number;
  y: number;
  width: number;
}

/** Tailles de SteamGridDB pour chaque emplacement. */
const SIZES: Record<Slot, { width: number; height: number; max: number }> = {
  portrait: { width: 600, height: 900, max: 1200 },
  landscape: { width: 920, height: 430, max: 1840 },
  hero: { width: 1920, height: 620, max: 3840 },
  // Un logo garde sa forme : celle-ci ne sert qu'à le montrer parmi les autres images.
  logo: { width: 640, height: 320, max: 1280 },
  // Steam la montre en tout petit, mais son cache en garde souvent de plus grandes.
  icon: { width: 64, height: 64, max: 256 },
};
export const ratioOf = (slot: Slot) => SIZES[slot].width / SIZES[slot].height;

/** Écart entre la forme de l'image et celle de l'emplacement. */
const distance = ({ width, height }: Source, slot: Slot) => Math.abs(Math.log(width / height / ratioOf(slot)));

/** Un logo peut avoir n'importe quelle forme : il n'y a rien à rogner. */
export const isFree = (slot: Slot) => slot === "logo";

/** Emplacement dont la forme ressemble le plus à celle de l'image. */
export function closestSlot(source: Source, slots: readonly Slot[] = SLOTS): Slot {
  const closest = slots
    .filter((slot) => !isFree(slot))
    .reduce((best, slot) => (distance(source, slot) < distance(source, best) ? slot : best));
  return source.transparent && closest !== "icon" ? "logo" : closest;
}

/** Un écart de quelques pixels ne se voit pas : Steam le rattrape. */
export const fits = (source: Source, slot: Slot) => isFree(slot) || distance(source, slot) < 0.02;

/** Le plus grand cadre qui tient dans l'image. */
export const widest = ({ width, height }: Source, slot: Slot) => Math.min(width, height * ratioOf(slot));
/** Le plus petit : au-delà, il ne resterait qu'un détail flou. */
export const narrowest = (source: Source, slot: Slot) => widest(source, slot) / 5;

const between = (min: number, value: number, max: number) => Math.max(min, Math.min(value, max));

/** Garde le cadre dans l'image. */
export function inside(source: Source, slot: Slot, { x, y, width }: Crop): Crop {
  const size = between(narrowest(source, slot), width, widest(source, slot));
  return {
    width: size,
    x: between(0, x, source.width - size),
    y: between(0, y, source.height - size / ratioOf(slot)),
  };
}

/** Change la taille du cadre autour de son centre. */
export function resize(source: Source, slot: Slot, crop: Crop, width: number): Crop {
  const size = between(narrowest(source, slot), width, widest(source, slot));
  const grown = size - crop.width;
  return inside(source, slot, { x: crop.x - grown / 2, y: crop.y - grown / ratioOf(slot) / 2, width: size });
}

/** Tire un coin du cadre jusqu'à un point de l'image. Le coin opposé ne bouge pas. */
export function pull(source: Source, slot: Slot, crop: Crop, corner: { left: boolean; top: boolean }, to: { x: number; y: number }): Crop {
  const ratio = ratioOf(slot);
  const anchor = {
    x: corner.left ? crop.x + crop.width : crop.x,
    y: corner.top ? crop.y + crop.width / ratio : crop.y,
  };
  const room = Math.min(
    corner.left ? anchor.x : source.width - anchor.x,
    (corner.top ? anchor.y : source.height - anchor.y) * ratio,
  );
  const wanted = Math.max(corner.left ? anchor.x - to.x : to.x - anchor.x, (corner.top ? anchor.y - to.y : to.y - anchor.y) * ratio);
  const width = Math.min(Math.max(narrowest(source, slot), wanted), room);
  return {
    width,
    x: corner.left ? anchor.x - width : anchor.x,
    y: corner.top ? anchor.y - width / ratio : anchor.y,
  };
}

export const whole = (source: Source, slot: Slot): Crop =>
  resize(source, slot, { x: source.width / 2, y: source.height / 2, width: 0 }, Infinity);

/** Taille de l'image rognée. Une très grande image est réduite à ce que Steam peut montrer. */
export function outputSize(slot: Slot, { width }: Crop) {
  const size = Math.max(1, Math.round(Math.min(width, SIZES[slot].max)));
  return { width: size, height: Math.max(1, Math.round(size / ratioOf(slot))) };
}

/** Moins de la moitié de la taille habituelle : l'image serait floue dans Steam. */
export const isSmall = (slot: Slot, width: number) => width < SIZES[slot].width / 2;

const image = (number: number, width: number, height: number, source: GridImage["source"]): GridImage => ({
  // Les numéros négatifs ne peuvent pas être ceux d'une image de SteamGridDB.
  id: -number - 1,
  url: `${IMPORT}${number}`,
  thumb: importedUrl(number),
  width,
  height,
  author: null,
  source,
});

export const keepWhole = (source: Source) => image(source.number, source.width, source.height, { from: source });

/** Rogne l'image affichée par `picture`, qui doit avoir été chargée avec `crossorigin`. */
export async function cropped(picture: HTMLImageElement, source: Source, slot: Slot, crop: Crop): Promise<GridImage> {
  const { width, height } = outputSize(slot, crop);
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext("2d")!;
  context.imageSmoothingQuality = "high";
  context.drawImage(picture, crop.x, crop.y, crop.width, crop.width / ratioOf(slot), 0, 0, width, height);
  const type = source.mime === "image/jpeg" ? source.mime : "image/png";
  const blob = await new Promise<Blob | null>((done) => canvas.toBlob(done, type, 0.95));
  if (!blob) throw { kind: "unknown_image", detail: "" };
  const number = await invoke<number>("import_crop", new Uint8Array(await blob.arrayBuffer()));
  return image(number, width, height, { from: source, crop });
}
