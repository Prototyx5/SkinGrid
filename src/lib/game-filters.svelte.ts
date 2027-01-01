import { SLOTS, type Slot } from "./api";
import { readChoices, readFlag, writeChoices, writeFlag } from "./preferences";

/** `custom` : l'image a été changée. `original` : c'est encore celle de Steam. */
export const STATES = ["all", "custom", "original"] as const;
export type State = (typeof STATES)[number];

const each = (state: State) => Object.fromEntries(SLOTS.map((slot) => [slot, state])) as Record<Slot, State>;

/** Filtre unique des versions 0.9.3 et antérieures : « none » ou le type d'image encore d'origine. */
function takeOldFilter(): readonly Slot[] {
  const old = localStorage.getItem("changes");
  localStorage.removeItem("changes");
  return old === "none" ? SLOTS : SLOTS.filter((slot) => slot === old);
}

function savedSlots() {
  const custom = readChoices("custom_slots", SLOTS);
  const original = [...readChoices("original_slots", SLOTS), ...takeOldFilter()];
  const saved = each("all");
  for (const slot of original) saved[slot] = "original";
  for (const slot of custom) saved[slot] = "custom";
  return saved;
}

/** Filtres de la liste des jeux. */
export class GameFilters {
  /** Au moins une image changée, peu importe laquelle. */
  #any = $state(readFlag("only_custom", false));
  slots = $state.raw(savedSlots());
  onlyCovered = $state(readFlag("only_covered", false));

  /** État commun à tout le jeu, que les choix par image peuvent aussi donner. */
  games: State = $derived.by(() => {
    const states = Object.values(this.slots);
    if (this.#any || states.includes("custom")) return "custom";
    return states.every((state) => state === "original") ? "original" : "all";
  });
  /** Le choix vaut pour tout le jeu : aucune image en particulier ne le dit déjà. */
  whole = $derived(this.#any || this.games === "original");
  /** Vrai si les images personnalisées comptent pour filtrer. */
  byImage = $derived(this.#any || Object.values(this.slots).some((state) => state !== "all"));
  active = $derived(this.byImage || this.onlyCovered);

  setGames(state: State) {
    this.#any = state === "custom";
    this.slots = each(state === "original" ? "original" : "all");
  }

  /** Retire le choix fait pour tout le jeu, sans toucher aux choix par image. */
  clearWhole() {
    if (this.#any) this.#any = false;
    else this.setGames("all");
  }

  setSlot(slot: Slot, state: State) {
    this.slots = { ...this.slots, [slot]: state };
    // « Modifiés » n'ajoute rien à une image modifiée, et contredit un jeu entièrement d'origine.
    if (state === "custom" || Object.values(this.slots).every((other) => other === "original")) this.#any = false;
  }

  clear() {
    this.setGames("all");
    this.onlyCovered = false;
  }

  /** Dit si les images personnalisées d'un jeu correspondent. `has` dit si une image a été changée. */
  matches(has: (slot: Slot) => boolean) {
    return (
      (!this.#any || SLOTS.some(has)) &&
      SLOTS.every((slot) => this.slots[slot] === "all" || (this.slots[slot] === "custom") === has(slot))
    );
  }

  save() {
    const having = (state: State) => SLOTS.filter((slot) => this.slots[slot] === state);
    writeFlag("only_custom", this.#any);
    writeChoices("custom_slots", having("custom"));
    writeChoices("original_slots", having("original"));
    writeFlag("only_covered", this.onlyCovered);
  }
}
