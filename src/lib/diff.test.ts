import { describe, expect, it } from 'vitest';

import { diffWords, MAX_DIFF_CELLS, tokenize, type Segment } from './diff';

/** Le texte affiché sans les suppressions : doit redonner exactement le résultat. */
const after = (segments: Segment[]) =>
  segments
    .filter((s) => s.kind !== 'del')
    .map((s) => s.text)
    .join('');

/** Écriture compacte : [mot] ajouté, {mot} supprimé. */
const compact = (segments: Segment[] | null) =>
  (segments ?? []).map((s) => (s.kind === 'ins' ? `[${s.text}]` : s.kind === 'del' ? `{${s.text}}` : s.text)).join('');

describe('tokenize', () => {
  it('découpe en mots et en espaces, sauts de ligne compris', () => {
    expect(tokenize('Salut  toi\nça va')).toEqual(['Salut', '  ', 'toi', '\n', 'ça', ' ', 'va']);
  });
  it('texte vide', () => {
    expect(tokenize('')).toEqual([]);
  });
});

describe('diffWords', () => {
  it('textes identiques : aucun changement', () => {
    const segments = diffWords('Bonjour à tous', 'Bonjour à tous');
    expect(segments).toEqual([{ kind: 'same', text: 'Bonjour à tous' }]);
  });

  it('un mot corrigé', () => {
    expect(compact(diffWords('Je suis aller au marché', 'Je suis allé au marché'))).toBe('Je suis {aller}[allé] au marché');
  });

  it('un mot ajouté et un mot supprimé', () => {
    expect(compact(diffWords('un très grand chien', 'un grand chien noir'))).toBe('un {très }grand chien[ noir]');
  });

  it('ponctuation collée au mot', () => {
    const segments = diffWords('peux tu me résumer ce doc stp', 'Peux-tu me résumer ce doc, stp ?');
    expect(compact(segments)).toBe('{peux tu}[Peux-tu] me résumer ce {doc}[doc,] stp[ ?]');
    expect(after(segments!)).toBe('Peux-tu me résumer ce doc, stp ?');
  });

  it('texte d\'origine vide : tout est ajouté', () => {
    expect(diffWords('', 'Bonjour')).toEqual([{ kind: 'ins', text: 'Bonjour' }]);
  });

  it('résultat vide : tout est supprimé', () => {
    expect(diffWords('Bonjour', '')).toEqual([{ kind: 'del', text: 'Bonjour' }]);
  });

  it('deux textes vides', () => {
    expect(diffWords('', '')).toEqual([]);
  });

  it('les espaces seuls ne sont ni surlignés ni barrés', () => {
    const segments = diffWords('Bonjour  à tous', 'Bonjour à tous')!;
    expect(segments.every((s) => s.kind === 'same')).toBe(true);
    expect(after(segments)).toBe('Bonjour à tous');
  });

  it('sauts de ligne gardés', () => {
    const segments = diffWords('Ligne un\nligne deux', 'Ligne une\nligne deux')!;
    expect(after(segments)).toBe('Ligne une\nligne deux');
    expect(compact(segments)).toBe('Ligne {un}[une]\nligne deux');
  });

  it('le résultat est toujours reconstitué à l\'identique', () => {
    const cases: [string, string][] = [
      ['Le chat dort.', 'Le chien dort profondément.'],
      ['a b c d e', 'e d c b a'],
      ['  espaces  au bord  ', 'espaces au bord'],
      ['Hello world', 'Bonjour le monde'],
    ];
    for (const [before, result] of cases) expect(after(diffWords(before, result)!)).toBe(result);
  });

  it('textes trop longs : pas de diff', () => {
    const words = Math.ceil(Math.sqrt(MAX_DIFF_CELLS) / 2) + 10;
    const long = Array.from({ length: words }, (_, k) => `mot${k}`).join(' ');
    expect(diffWords(long, long + ' fin')).toBeNull();
  });
});
