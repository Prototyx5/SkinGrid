import { en } from "./en";
import { fr } from "./fr";

const dictionaries = { en, fr };
export type Language = keyof typeof dictionaries;

/** Chaque langue se présente dans sa propre langue. */
export const languages: { id: Language; name: string }[] = [
  { id: "en", name: "English" },
  { id: "fr", name: "Français" },
];

class I18n {
  #language = $state<Language>("en");
  readonly t = $derived(dictionaries[this.#language]);
  readonly #time = $derived(new Intl.DateTimeFormat(this.#language, { timeStyle: "short" }));
  readonly #number = $derived(new Intl.NumberFormat(this.#language));

  get language() {
    return this.#language;
  }
  set language(language: Language) {
    this.#language = language;
    document.documentElement.lang = language;
  }

  time = (value: Date) => this.#time.format(value);
  number = (value: number) => this.#number.format(value);
}

export const i18n = new I18n();
