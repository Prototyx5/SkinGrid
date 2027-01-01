/** Fin de l'adresse d'une image à ne montrer que floutée. */
export const BLUR = "#blur";
export const isBlurred = (url: string) => url.endsWith(BLUR);
export const isVideo = (url: string) => /\.webm(?:[?#]|$)/i.test(url);
