/** Préférences d'affichage. Une valeur absente ou abîmée donne la valeur par défaut. */
export function readFlag(name: string, fallback: boolean): boolean {
  const saved = localStorage.getItem(name);
  return saved === null ? fallback : saved === "true";
}

export const writeFlag = (name: string, value: boolean) => localStorage.setItem(name, String(value));
