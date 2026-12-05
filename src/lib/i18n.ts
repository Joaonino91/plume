import languages from '../i18n/languages.json';

export interface Language {
  code: string;
  name: string;
}

type Table = Record<string, string>;
type Vars = Record<string, string | number>;

/** Langues de l'interface, dans l'ordre de src/i18n/languages.json. */
export const LANGUAGES: Language[] = languages;
/** Langue de référence : une clé absente ailleurs est prise ici. */
export const REFERENCE = 'fr';
const FALLBACK = 'en';

// Charge automatiquement tous les fichiers de src/i18n/ : ajouter une langue ne demande pas de toucher à ce code.
const files = import.meta.glob<Table>('../i18n/*.json', { eager: true, import: 'default' });
const tables: Record<string, Table> = {};
for (const { code } of LANGUAGES) {
  const table = files[`../i18n/${code}.json`];
  if (table) tables[code] = table;
}

let current = REFERENCE;

/** Plume tourne sur Android : les textes en `.android` remplacent ceux de Windows (pas de Ctrl + C + C…). */
export const IS_ANDROID = typeof navigator !== 'undefined' && /Android/.test(navigator.userAgent);

export function setLang(code: string): void {
  current = tables[code] ? code : FALLBACK;
  document.documentElement.lang = current;
}

function lookup(key: string): string {
  if (IS_ANDROID) {
    const android = tables[current]?.[`${key}.android`] ?? tables[REFERENCE]?.[`${key}.android`];
    if (android) return android;
  }
  return tables[current]?.[key] ?? tables[REFERENCE]?.[key] ?? key;
}

/**
 * Texte traduit pour une clé. `{shortcut}` est remplacé par le raccourci dans la langue courante
 * (Strg + C + C en allemand), les nombres sont formatés à la façon de la langue.
 */
export function t(key: string, vars: Vars = {}): string {
  const raw = lookup(key);
  const all: Vars = { shortcut: tables[current]?.['shortcut.trigger'] ?? 'Ctrl + C + C', ...vars };
  return raw.replace(/\{(\w+)\}/g, (match, name: string) => {
    if (!(name in all)) return match;
    const value = all[name];
    return typeof value === 'number' ? new Intl.NumberFormat(current).format(value) : value;
  });
}
