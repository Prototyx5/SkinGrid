/** Préférences d'affichage. Une valeur absente ou abîmée donne la valeur par défaut. */
export function readFlag(name: string, fallback: boolean): boolean {
  const saved = localStorage.getItem(name);
  return saved === null ? fallback : saved === "true";
}

export const writeFlag = (name: string, value: boolean) => localStorage.setItem(name, String(value));

export function readNumber(name: string): number | undefined {
  const saved = Number(localStorage.getItem(name) ?? NaN);
  return Number.isFinite(saved) ? saved : undefined;
}

export function writeNumber(name: string, value: number | undefined) {
  if (value === undefined) localStorage.removeItem(name);
  else localStorage.setItem(name, String(value));
}

export function readChoice<T extends string>(name: string, choices: readonly T[]): T {
  const saved = localStorage.getItem(name);
  return choices.find((choice) => choice === saved) ?? choices[0];
}

/** Liste de choix. Une valeur inconnue est ignorée. */
export function readChoices<T extends string>(name: string, choices: readonly T[]): T[] {
  const saved = localStorage.getItem(name)?.split(",") ?? [];
  return choices.filter((choice) => saved.includes(choice));
}

export const writeChoices = (name: string, values: string[]) => localStorage.setItem(name, values.join(","));

export const writeChoice = (name: string, value: string) => localStorage.setItem(name, value);
