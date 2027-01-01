import { storeImages, type Game, type StoreImages } from "./api";

/** Adresse habituelle des images d'origine. Les jeux récents en utilisent une autre. */
const usual = (appId: number, file: string) =>
  `https://shared.steamstatic.com/store_item_assets/steam/apps/${appId}/${file}`;

const BATCH = 50;
const known = new Map<number, Promise<StoreImages | undefined>>();
let waiting = new Map<number, (images: StoreImages | undefined) => void>();

async function flush() {
  const batch = waiting;
  waiting = new Map();
  let found: StoreImages[] = [];
  try {
    found = await storeImages([...batch.keys()]);
  } catch {
    // Sans réponse, le nom du jeu remplace l'image ; on réessaiera au prochain affichage.
    for (const appId of batch.keys()) known.delete(appId);
  }
  const byId = new Map(found.map((images) => [images.app_id, images]));
  for (const [appId, resolve] of batch) resolve(byId.get(appId));
}

/** Demande à la boutique les vraies adresses, en regroupant les jeux affichés ensemble. */
function fromStore(appId: number) {
  let images = known.get(appId);
  if (!images) {
    images = new Promise((resolve) => {
      if (waiting.size === 0) setTimeout(flush, 50);
      waiting.set(appId, resolve);
      if (waiting.size >= BATCH) flush();
    });
    known.set(appId, images);
  }
  return images;
}

/** Sources à essayer l'une après l'autre, tant que l'image ne se charge pas. */
export async function* coverSources(appId: number, custom?: string) {
  if (custom) yield custom;
  yield usual(appId, "library_600x900.jpg");
  yield* (await fromStore(appId))?.covers ?? [];
  yield usual(appId, "header.jpg");
}

/** Icône du jeu, la même que dans la liste de Steam. Elle ne fait souvent que 32 pixels. */
export async function* iconSources({ app_id, icon }: Game, custom?: string) {
  if (custom) yield custom;
  if (!icon) return;
  yield `https://shared.steamstatic.com/community_assets/images/apps/${app_id}/${icon}.jpg`;
  yield `https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/${app_id}/${icon}.jpg`;
}

export async function* heroSources(appId: number, custom?: string) {
  if (custom) yield custom;
  yield usual(appId, "library_hero.jpg");
  const hero = (await fromStore(appId))?.hero;
  if (hero) yield hero;
}
