import { describe, expect, it } from 'vitest';

import languages from './languages.json';

type Table = Record<string, string>;

const files = import.meta.glob<Table>('./*.json', { eager: true, import: 'default' });
const reference = files['./fr.json'];
const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

describe('fichiers de traduction', () => {
  it('le français existe : c\'est la langue de référence', () => {
    expect(reference).toBeDefined();
  });

  it('les 5 langues de départ sont dans la liste', () => {
    expect(languages.map((l) => l.code)).toEqual(expect.arrayContaining(['fr', 'en', 'es', 'de', 'it']));
  });

  for (const { code } of languages) {
    describe(code, () => {
      const table = files[`./${code}.json`];

      it('a son fichier', () => {
        expect(table).toBeDefined();
      });

      it('a exactement les mêmes clés que le français', () => {
        expect(Object.keys(table).sort()).toEqual(Object.keys(reference).sort());
      });

      it("n'a aucun texte vide", () => {
        for (const [key, value] of Object.entries(table)) expect(value.trim(), key).not.toBe('');
      });

      it('a les mêmes variables que le français', () => {
        for (const [key, value] of Object.entries(table)) expect(placeholders(value), key).toEqual(placeholders(reference[key]));
      });

      it("n'a aucun tiret cadratin", () => {
        for (const [key, value] of Object.entries(table)) expect(value, key).not.toContain('—');
      });

      it("parle de Plume, jamais de Claude (le nom des IA vient seulement de la liste des fournisseurs)", () => {
        for (const [key, value] of Object.entries(table)) expect(value, key).not.toMatch(/claude|anthropic/i);
      });
    });
  }

  it('en français, pas de virgule après « et »', () => {
    for (const [key, value] of Object.entries(reference)) expect(value, key).not.toMatch(/\bet,/);
  });
});
