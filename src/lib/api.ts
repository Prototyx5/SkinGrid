import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import type { Crop, Source } from "./crop";
import { i18n, type Language } from "./i18n/index.svelte";

export interface Game {
  app_id: number;
  name: string;
  playtime_minutes: number;
  /** Membres de la famille qui possèdent ce jeu. */
  owners?: string[];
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
export const SLOTS = ["portrait", "landscape", "hero"] as const;
export type Slot = (typeof SLOTS)[number];

export interface Filters {
  nsfw_only: boolean;
  animated: boolean;
}

/** Styles de SteamGridDB, dans l'ordre du site. `material` y est affiché « Minimal ». */
export const STYLES = ["alternate", "white_logo", "no_logo", "blurred", "material"] as const;
export type Style = (typeof STYLES)[number];

/** Styles qui n'existent que pour les jaquettes : ils ne cachent aucune bannière. */
const COVER_ONLY: readonly Style[] = ["white_logo", "no_logo"];
export const hasStyle = (slot: Slot, style: Style) => slot !== "hero" || !COVER_ONLY.includes(style);

export interface GridImage {
  id: number;
  url: string;
  thumb: string;
  width: number;
  height: number;
  author: { name: string | null } | null;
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
}

/** Renvoie la nouvelle version de l'app, ou `null` si celle-ci est à jour. */
export const checkUpdate = () => invoke<Update | null>("check_update");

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
}

export interface Place {
  app_id: number;
  slot: Slot;
}

export const customImages = () => invoke<{ folder: string; images: CustomImage[] }>("custom_images");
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
  picture.src = url;
  try {
    await picture.decode();
  } catch {
    throw { kind: "unknown_image", detail: "" } satisfies AppError;
  }
  return { ...imported, url, width: picture.naturalWidth, height: picture.naturalHeight };
}
