import { invoke } from "@tauri-apps/api/core";

export interface Game {
  app_id: number;
  name: string;
  playtime_minutes: number;
  /** Membres de la famille qui possèdent ce jeu. */
  owners?: string[];
}

export interface AppError {
  kind: string;
  message: string;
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

export type Slot = "portrait" | "landscape" | "hero";

export interface Filters {
  nsfw_only: boolean;
  animated: boolean;
}

export interface GridImage {
  id: number;
  url: string;
  thumb: string;
  width: number;
  height: number;
  author: { name: string | null } | null;
}

export const listImages = (appId: number, slot: Slot, filters: Filters, page: number) =>
  invoke<{ images: GridImage[]; has_more: boolean }>("list_images", { appId, slot, filters, page });

/** Parmi ces jeux, ceux qui ont au moins une image avec ces filtres. */
export const gamesWithImages = (appIds: number[], filters: Filters) =>
  invoke<number[]>("games_with_images", { appIds, filters });

export const getSetup = () => invoke<Setup>("get_setup");
export const listGames = () => invoke<Game[]>("list_games");
export const storeImages = (appIds: number[]) => invoke<StoreImages[]>("store_images", { appIds });

export const listFamily = (interactive: boolean) => invoke<Game[]>("list_family", { interactive });
export const familyLogOut = () => invoke<void>("family_log_out");

/** Image personnalisée déjà présente dans Steam. */
export interface CustomImage {
  app_id: number;
  slot: Slot;
  path: string;
  modified: number;
  restorable: boolean;
}

export interface Choice {
  slot: Slot;
  url: string;
}

export const customImages = () => invoke<CustomImage[]>("custom_images");
export const applyImages = (appId: number, choices: Choice[]) =>
  invoke<void>("apply_images", { appId, choices });
export const restoreImages = (appId: number) => invoke<void>("restore_images", { appId });
/** Renvoie le dossier choisi, ou `null` si la personne annule. */
export const saveImages = (game: string, choices: Choice[]) =>
  invoke<string | null>("save_images", { game, choices });

export const saveSetup = (profile: string, steamKey: string, steamgriddbKey: string) =>
  invoke<Game[]>("save_setup", { profile, steamKey, steamgriddbKey });

const messages: Record<string, string> = {
  missing_key: "Ajoutez votre clé Steam pour continuer.",
  invalid_key: "Steam a refusé cette clé. Vérifiez qu'elle est copiée en entier.",
  missing_grid_key: "Ajoutez votre clé SteamGridDB dans les réglages pour voir les images.",
  invalid_grid_key: "SteamGridDB a refusé cette clé. Vérifiez-la dans les réglages.",
  invalid_steam_id: "Ce compte n'est pas reconnu. Collez l'adresse du profil ou son SteamID64.",
  profile_not_found: "Aucun profil Steam ne porte ce nom.",
  private_library:
    "La liste des jeux de ce compte est privée. Utilisez la clé de ce même compte, ou rendez les détails de jeu publics dans Steam.",
  login_required: "Connectez-vous à Steam pour voir les jeux de votre famille.",
  family_refused: "Vous êtes connecté, mais Steam refuse de donner la liste de votre famille à l'app.",
  wrong_account: "Vous vous êtes connecté avec un autre compte que celui des réglages.",
  no_family: "Ce compte ne fait partie d'aucune famille Steam.",
  steam_not_found: "Steam est introuvable sur cet ordinateur.",
  account_not_on_computer:
    "Ce compte Steam n'a jamais été utilisé sur cet ordinateur. Connectez-le d'abord dans Steam.",
  unknown_image: "Cette image n'est pas utilisable. Choisissez-en une autre.",
  rate_limited: "Trop de requêtes envoyées. Réessayez dans quelques minutes.",
  timeout: "Le serveur met trop de temps à répondre. Réessayez dans un instant.",
  bad_response: "Le serveur a envoyé une réponse inattendue. Réessayez dans un instant.",
};

export const errorKind = (error: unknown) =>
  error && typeof error === "object" && "kind" in error ? (error as AppError).kind : undefined;

export function errorMessage(error: unknown): string {
  if (error && typeof error === "object" && "kind" in error) {
    const { kind, message } = error as AppError;
    if (kind === "network") return `Connexion au serveur impossible (${message}).`;
    return messages[kind] ?? `Erreur : ${message}`;
  }
  return `Erreur : ${String(error)}`;
}
