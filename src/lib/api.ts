import { invoke } from "@tauri-apps/api/core";

export interface Game {
  app_id: number;
  name: string;
  playtime_minutes: number;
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
  mime: string;
  author: { name: string } | null;
}

export const listImages = (appId: number, slot: Slot, filters: Filters, page: number) =>
  invoke<{ images: GridImage[]; has_more: boolean }>("list_images", { appId, slot, filters, page });

export const getSetup = () => invoke<Setup>("get_setup");
export const listGames = () => invoke<Game[]>("list_games");
export const storeImages = (appIds: number[]) => invoke<StoreImages[]>("store_images", { appIds });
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
  rate_limited: "Trop de requêtes envoyées. Réessayez dans quelques minutes.",
  network: "Connexion impossible. Vérifiez votre accès à Internet, puis réessayez.",
};

export function errorMessage(error: unknown): string {
  if (error && typeof error === "object" && "kind" in error) {
    const { kind, message } = error as AppError;
    return messages[kind] ?? `Erreur : ${message}`;
  }
  return `Erreur : ${String(error)}`;
}
