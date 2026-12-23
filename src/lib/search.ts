/** Ignore la casse, les accents et la ponctuation (« Pokémon: X » → « pokemon x »). */
export const normalize = (text: string) =>
  text
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[^\p{L}\p{N}]+/gu, " ")
    .trim();
