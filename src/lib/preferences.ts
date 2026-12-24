/** Préférences d'affichage. Une valeur absente ou abîmée donne la valeur par défaut. */
export function readFlag(name: string, fallback: boolean): boolean {
  const saved = localStorage.getItem(name);
  return saved === null ? fallback : saved === "true";
}

export const writeFlag = (name: string, value: boolean) => localStorage.setItem(name, String(value));

export function readChoice<T extends string>(name: string, choices: readonly T[]): T {
  const saved = localStorage.getItem(name);
  return choices.find((choice) => choice === saved) ?? choices[0];
}

export const writeChoice = (name: string, value: string) => localStorage.setItem(name, value);
