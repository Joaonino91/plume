import { describe, expect, it } from 'vitest';

import languages from './languages.json';

type Table = Record<string, string>;

const files = import.meta.glob<Table>('./*.json', { eager: true, import: 'default' });

/**
 * Les deux entrées de Plume dans le menu de sélection de texte d'Android (« Traduire avec Plume »,
 * « Corriger avec Plume ») sont des textes d'Android, dans `res/values-xx/menu.xml` (`values` :
 * l'anglais, la langue par défaut). Ils doivent rester ceux de `menu.translate` et `menu.fix`.
 */
const RES = '../../src-tauri/gen/android/app/src/main/res';
const menus = import.meta.glob<string>('../../src-tauri/gen/android/app/src/main/res/*/menu.xml', {
  eager: true,
  query: '?raw',
  import: 'default',
});

function readMenu(code: string): Table {
  const xml = menus[`${RES}/${code === 'en' ? 'values' : `values-${code}`}/menu.xml`];
  if (!xml) return {};
  return Object.fromEntries([...xml.matchAll(/<string name="(\w+)">([^<]*)<\/string>/g)].map(([, name, value]) => [name, value]));
}

describe("menu de sélection d'Android", () => {
  for (const { code } of languages) {
    it(`${code} : mêmes libellés que menu.translate et menu.fix`, () => {
      const menu = readMenu(code);
      const table = files[`./${code}.json`];
      expect(menu.menu_translate).toBe(table['menu.translate']);
      expect(menu.menu_fix).toBe(table['menu.fix']);
    });
  }
});
