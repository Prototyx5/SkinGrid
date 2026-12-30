/** Une ligne de la mosaïque : la place de chaque image dans la liste, et sa largeur. */
export interface Line {
  height: number;
  tiles: { index: number; width: number }[];
}

const GAP = 12;
const HEIGHT = 116;
/** Hauteurs qu'une ligne peut prendre pour tomber juste : au-delà, elle jurerait avec ses voisines. */
const [LOW, HIGH] = [96, 144];
/** Une image peut avancer de quelques places pour combler un trou, sans quitter ses voisines pour si peu. */
const JUMP = 0.02;

/**
 * Range des images de proportions différentes en lignes pleines, sans les déformer.
 * La première image qui reste ouvre toujours la ligne : l'ordre de la liste est presque gardé.
 */
export function arrange(ratios: number[], width: number): Line[] {
  if (width <= 0) return [];
  let best: { lines: Line[]; cost: number } | undefined;
  // La hauteur visée décide de ce qui reste pour la dernière ligne : on garde celle qui la remplit le mieux.
  for (let target = HEIGHT - 12; target <= HEIGHT + 16; target += 4) {
    const plan = fill(ratios, width, target);
    if (!best || plan.cost < best.cost) best = plan;
  }
  return best!.lines;
}

function fill(ratios: number[], width: number, target: number) {
  let left = ratios.map((_, index) => index);
  const lines: Line[] = [];
  let cost = Math.abs(target - HEIGHT) / 400;
  while (left.length) {
    const natural = left.reduce((sum, index) => sum + ratios[index] * target + GAP, -GAP);
    if (natural > width) {
      const chosen = pick(left, ratios, width, target);
      cost += chosen.cost;
      const full = chosen.height <= HIGH;
      lines.push(line(chosen.places.map((place) => left[place]), ratios, width, full ? chosen.height : target, full));
      const taken = new Set(chosen.places);
      left = left.filter((_, place) => !taken.has(place));
      continue;
    }
    // Dernière ligne : elle s'étire si elle est presque pleine, et s'arrête sinon où s'arrêtent ses images.
    const fitted = heightOf(left, ratios, width);
    const full = fitted <= HIGH;
    if (!full && lines.length) cost += 1 - natural / width;
    lines.push(line(left, ratios, width, full ? fitted : target, full));
    break;
  }
  return { lines, cost };
}

/** Hauteur à laquelle ces images remplissent exactement la largeur. */
const heightOf = (indexes: number[], ratios: number[], width: number) =>
  (width - GAP * (indexes.length - 1)) / indexes.reduce((sum, index) => sum + ratios[index], 0);

/** Les images de la ligne suivante : la première qui reste, et celles qui complètent le mieux la largeur. */
function pick(left: number[], ratios: number[], width: number, target: number) {
  // Les images de mêmes proportions se valent : seul leur nombre compte, et on prend les premières.
  const kinds = new Map<number, number[]>();
  left.forEach((index, place) => {
    const group = kinds.get(ratios[index]);
    if (group) group.push(place);
    else kinds.set(ratios[index], [place]);
  });
  const groups = [...kinds.values()];
  // Seule sur sa ligne, une image tient toujours.
  let best = { places: [0], height: heightOf([left[0]], ratios, width), cost: Infinity };

  const extend = (group: number, places: number[]) => {
    const height = heightOf(places.map((place) => left[place]), ratios, width);
    if (height < LOW) return;
    if (group === groups.length) {
      const moved = places.reduce((sum, place, rank) => sum + Math.max(0, place - rank), 0);
      const cost = Math.abs(Math.log(height / target)) + moved * JUMP + (height > HIGH ? 1 : 0);
      if (cost < best.cost) best = { places, height, cost };
      return;
    }
    const first = group === 0 ? 1 : 0;
    for (let count = first; count <= groups[group].length; count++) {
      const next = [...places, ...groups[group].slice(first, count)].sort((a, b) => a - b);
      if (heightOf(next.map((place) => left[place]), ratios, width) < LOW) break;
      extend(group + 1, next);
    }
  };
  extend(0, [0]);
  return best;
}

/** Des bords posés sur des pixels entiers. Seule la dernière ligne peut ne pas aller jusqu'au bout. */
function line(indexes: number[], ratios: number[], width: number, height: number, full: boolean): Line {
  let end = 0;
  let previous = 0;
  const tiles = indexes.map((index, rank) => {
    end += ratios[index] * height;
    const edge = full && rank === indexes.length - 1 ? width - GAP * rank : Math.round(end);
    const tile = { index, width: edge - previous };
    previous = edge;
    return tile;
  });
  return { height: Math.round(height), tiles };
}
