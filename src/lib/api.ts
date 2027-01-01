import { Channel, convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Crop, Source } from "./crop";
import { i18n, type Language } from "./i18n/index.svelte";

export interface Game {
  app_id: number;
  name: string;
  playtime_minutes: number;
  /** Membres de la famille qui possèdent ce jeu. */
  owners?: string[];
  /** Nom de son icône. Vide : Steam n'en a pas, et il n'y a rien à remplacer. */
  icon: string;
}

export interface AppError {
  kind: string;
  /** Précision technique, souvent vide. */
  detail: string;
}

export interface StoreImages {
  app_id: number;
  covers: string[];
  hero: string | null;
}

export interface Setup {
  steam_id: string | null;
  has_steam_key: boolean;
  has_steamgriddb_key: boolean;
  accounts: { steam_id: string; name: string; most_recent: boolean }[];
}

/** Dans l'ordre des onglets. */
export const SLOTS = ["portrait", "landscape", "hero", "logo", "icon"] as const;
export type Slot = (typeof SLOTS)[number];

export interface Filters {
  nsfw_only: boolean;
  animated: boolean;
}

/** Styles de SteamGridDB, dans l'ordre du site. `material` y est affiché « Minimal ». */
const IMAGE_STYLES = ["alternate", "white_logo", "no_logo", "blurred", "material"] as const;
const LOGO_STYLES = ["official", "white", "black", "custom"] as const;
export const STYLES = [...IMAGE_STYLES, ...LOGO_STYLES] as const;
export type Style = (typeof STYLES)[number];

/** Styles à proposer dans un onglet. Les logos et les icônes ont les leurs. */
export const stylesOf = (slot: Slot): readonly Style[] =>
  slot === "logo" || slot === "icon" ? LOGO_STYLES : IMAGE_STYLES;

/** Styles proposés dans ces onglets, mais qui n'y existent pas : ils n'y cachent rien. */
const ABSENT: Partial<Record<Slot, readonly Style[]>> = { hero: ["white_logo", "no_logo"], icon: ["white", "black"] };
export const hasStyle = (slot: Slot, style: Style) =>
  stylesOf(slot).includes(style) && !ABSENT[slot]?.includes(style);

export interface Author {
  name: string | null;
  steam64?: string | null;
  avatar?: string | null;
}

/** Le compte Steam distingue deux auteurs du même nom. */
export const isSameAuthor = (a: Author, b: Author | null) =>
  !!b && (a.steam64 && b.steam64 ? a.steam64 === b.steam64 : a.name === b.name);

export interface GridImage {
  id: number;
  url: string;
  thumb: string;
  width: number;
  height: number;
  /** Pour une image de l'ordinateur, présent seulement si la personne l'a dite NSFW. */
  nsfw?: boolean;
  author: Author | null;
  /** Image de l'ordinateur dont celle-ci vient, et la partie gardée. */
  source?: { from: Source; crop?: Crop };
}

/** Sans style demandé, ils sont tous acceptés. */
export const listImages = (appId: number, slot: Slot, filters: Filters, styles: Style[], page: number) =>
  invoke<{ images: GridImage[]; has_more: boolean; pages: number }>("list_images", { appId, slot, filters, styles, page });

/** Parmi ces jeux, ceux qui ont au moins une image avec ces filtres. */
export const gamesWithImages = (appIds: number[], filters: Filters) =>
  invoke<number[]>("games_with_images", { appIds, filters });

export const getPreferences = () =>
  invoke<{ language: Language | null; keep_images: boolean }>("get_preferences");
export const setLanguage = (language: Language) => invoke<void>("set_language", { language });

export interface Update {
  version: string;
  url: string;
  /** Taille du fichier, en octets. */
  size: number;
  /** L'app peut écrire dans son dossier, donc se remplacer. */
  writable: boolean;
}

/** Renvoie la nouvelle version de l'app, ou `null` si celle-ci est à jour. */
export const checkUpdate = () => invoke<Update | null>("check_update");
/** Renvoie `false` si le téléchargement a été annulé. */
export function downloadUpdate(onprogress: (received: number) => void) {
  const progress = new Channel<number>();
  progress.onmessage = onprogress;
  return invoke<boolean>("download_update", { progress });
}
/** Arrête le téléchargement, ou oublie la version déjà prête. */
export const cancelUpdate = () => invoke<void>("cancel_update");
/** Remplace l'app et la rouvre. Ne revient que si elle n'a pas pu être remplacée. */
export const installUpdate = () => invoke<void>("install_update");
/** Ce que la dernière mise à jour a donné. À appeler une fois l'interface affichée. */
export const updateOutcome = () => invoke<"installed" | "failed" | null>("update_outcome");

/** Ouvre une page dans le navigateur de la personne. */
export const openLink = (url: string) => invoke<void>("open_link", { url });
/** Ouvre le dossier où Steam range les images personnalisées. */
export const openSteamFolder = () => invoke<void>("open_steam_folder");
/** Ouvre le dossier du dernier téléchargement. */
export const openSavedFolder = () => invoke<void>("open_saved_folder");

export const getSetup = () => invoke<Setup>("get_setup");
export const listGames = () => invoke<Game[]>("list_games");
export const storeImages = (appIds: number[]) => invoke<StoreImages[]>("store_images", { appIds });

export const listFamily = (interactive: boolean) => invoke<Game[]>("list_family", { interactive });
export const familyLogOut = () => invoke<void>("family_log_out");

/** Image personnalisée déjà présente dans Steam. */
export interface CustomImage {
  app_id: number;
  slot: Slot;
  modified: number;
  /** Posée par l'app. */
  restorable: boolean;
  /** L'app a remplacé une autre image personnalisée, qu'elle peut remettre. */
  had_previous: boolean;
  /** Numéro SteamGridDB de l'image, si l'app l'a posée. */
  image: number | null;
  /** Jeu ajouté à la main dans Steam, qui n'a pas d'image d'origine. */
  non_steam: boolean;
  /** SteamGridDB la dit NSFW. `null` si l'app ne l'a pas encore cherché. */
  nsfw: boolean | null;
}

export interface Removal {
  removed: number;
  failed: number;
}

export interface Choice {
  slot: Slot;
  url: string;
  /** Numéro SteamGridDB. Absent pour une image de l'ordinateur. */
  id?: number;
  nsfw?: boolean;
}

export interface Place {
  app_id: number;
  slot: Slot;
}

export const customImages = () => invoke<{ folder: string; images: CustomImage[]; lost_icons: number[] }>("custom_images");
/** Cherche si ces images d'un même emplacement sont NSFW. Renvoie les jeux pour lesquels c'est le cas. */
export const checkNsfw = (slot: Slot, images: CustomImage[]) =>
  invoke<number[]>("check_nsfw", { slot, images: images.map(({ app_id, image }) => ({ app_id, image })) });
/** Remet les icônes que Steam a remplacées par celles d'origine. */
export const putIconsBack = () => invoke<void>("put_icons_back");
/** Laisse à Steam les icônes qu'il a remises. */
export const forgetLostIcons = () => invoke<void>("forget_lost_icons");
/** Renvoie les images que Steam avait perdues et que l'app vient de remettre. */
export const keepImages = () => invoke<Place[]>("keep_images");
export const setKeepImages = (keep: boolean) => invoke<void>("set_keep_images", { keep });
export const takeOffImages = (places: Place[]) => invoke<void>("take_off_images", { places });
/** Retire des images de Steam, qui reprend celles d'origine. */
export const removeImages = (places: Place[]) => invoke<Removal>("remove_images", { places });
/** Retire les images de tous les jeux Steam. */
export const resetImages = () => invoke<Removal>("reset_images");
/** Remet les images du dernier retrait. */
export const undoRemoval = () => invoke<void>("undo_removal");
/** Ferme puis relance Steam. */
/** Dit à l'app si fermer la fenêtre ferait perdre quelque chose. */
export const setUnsaved = (unsaved: boolean) => invoke<void>("set_unsaved", { unsaved });
/** Ferme l'app sans plus rien demander. */
export const quit = () => invoke<void>("quit");

export const restartSteam = () => invoke<void>("restart_steam");
export const applyImages = (appId: number, choices: Choice[]) =>
  invoke<void>("apply_images", { appId, choices });
export const restoreImages = (appId: number) => invoke<void>("restore_images", { appId });
/** Renvoie le dossier choisi, ou `null` si la personne annule. */
export const saveImages = (game: string, choices: Choice[]) =>
  invoke<string | null>("save_images", { game, choices });

/** Un copier-coller apporte souvent des espaces ou un retour à la ligne. */
export const cleanKey = (key: string) => key.replace(/\s+/g, "");
/** Un champ vide garde la clé déjà enregistrée. */
export const saveSetup = (profile: string, steamKey: string, steamgriddbKey: string) =>
  invoke<Game[]>("save_setup", { profile, steamKey, steamgriddbKey });

export const errorKind = (error: unknown) =>
  error && typeof error === "object" && "kind" in error ? (error as AppError).kind : undefined;

export function errorMessage(error: unknown): string {
  const { t } = i18n;
  if (!errorKind(error)) return t.unknownError(String(error));
  const { kind, detail } = error as AppError;
  if (kind === "network") return t.networkError(detail);
  if (kind === "status") return t.serverError(detail);
  if (kind === "storage") return t.storageError(detail);
  return t.errors[kind] ?? t.unknownError(kind);
}

export const IMPORT = "import:";
export const isImported = (image: GridImage | undefined) => !!image?.url.startsWith(IMPORT);
/** Adresse affichable de l'image entière. */
export const fullImage = (image: GridImage) => (isImported(image) ? image.thumb : image.url);
export const importedUrl = (number: number) => `${convertFileSrc("", "steam-image")}import/${number}`;

/** Demande une image de l'ordinateur. Renvoie `null` si la personne annule. */
export async function importImage(): Promise<Source | null> {
  const imported = await invoke<Pick<Source, "number" | "animated" | "mime"> | null>("import_image");
  if (!imported) return null;
  const url = importedUrl(imported.number);
  const picture = new Image();
  // Sans cela, les pixels de l'image ne pourraient pas être lus.
  picture.crossOrigin = "anonymous";
  picture.src = url;
  try {
    await picture.decode();
  } catch {
    throw { kind: "unknown_image", detail: "" } satisfies AppError;
  }
  return {
    ...imported,
    url,
    width: picture.naturalWidth,
    height: picture.naturalHeight,
    transparent: isTransparent(picture),
  };
}

/** Un logo se reconnaît à son fond transparent. Une petite copie suffit pour le voir. */
function isTransparent(picture: HTMLImageElement) {
  const size = 48;
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = size;
  const context = canvas.getContext("2d")!;
  context.drawImage(picture, 0, 0, size, size);
  const { data } = context.getImageData(0, 0, size, size);
  let clear = 0;
  for (let i = 3; i < data.length; i += 4) if (data[i] < 128) clear++;
  return clear > (size * size) / 20;
}
