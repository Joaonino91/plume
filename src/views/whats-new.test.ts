import { describe, expect, it } from 'vitest';

import reference from '../i18n/fr.json';
import { CHANGELOG, compareVersions, newsKeys, TEASER_ITEMS, teaserSeen } from './whats-new';

const version = (text: string) => text.split('.').map(Number);

describe('« Quoi de neuf »', () => {
  it('chaque version a ses nouveautés dans les fichiers de langue', () => {
    for (const entry of CHANGELOG) {
      expect(entry.items, entry.version).toBeGreaterThan(0);
      for (const key of newsKeys(entry.version, entry.items)) expect(reference, key).toHaveProperty([key]);
    }
  });

  it('la carte qui annonce la suite a tous ses textes', () => {
    for (const key of ['whatsNew.next', 'teaser.kicker', 'teaser.title', 'teaser.intro', 'teaser.ok', ...TEASER_ITEMS]) {
      expect(reference, key).toHaveProperty([key]);
    }
  });

  it('aucune nouveauté oubliée dans les fichiers de langue', () => {
    const listed = new Set(CHANGELOG.flatMap((entry) => newsKeys(entry.version, entry.items)));
    // Une variante Mac ou Android (« news.v112.1.mac ») remplace une nouveauté de la liste, elle n'en ajoute pas.
    const inFiles = Object.keys(reference)
      .filter((key) => key.startsWith('news.'))
      .map((key) => key.replace(/\.(mac|android)$/, ''));
    expect(inFiles.filter((key) => !listed.has(key))).toEqual([]);
  });

  it('la version de l\'app est la première de la liste', async () => {
    const { default: pkg } = await import('../../package.json');
    expect(CHANGELOG[0].version).toBe(pkg.version);
  });

  it('la carte qui annonce la suite ne revient pas pour qui l\'a déjà vue', () => {
    // Depuis la 1.2.5 (qui l'avait montrée) : rien. Depuis la 1.2.0 : la carte s'affiche.
    expect(teaserSeen('1.2.5')).toBe(true);
    expect(teaserSeen('1.2.6')).toBe(true);
    expect(teaserSeen('1.2.7')).toBe(true);
    expect(teaserSeen('1.2.0')).toBe(false);
    expect(teaserSeen('1.1.2')).toBe(false);
    expect(teaserSeen('')).toBe(false);
    expect(compareVersions('1.10.0', '1.9.9')).toBeGreaterThan(0);
    expect(compareVersions('1.2.6', '1.2.6')).toBe(0);
  });

  it('les versions vont de la plus récente à la plus ancienne', () => {
    for (let i = 1; i < CHANGELOG.length; i++) {
      const [a, b] = [version(CHANGELOG[i - 1].version), version(CHANGELOG[i].version)];
      const newer = a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
      expect(newer, `${CHANGELOG[i - 1].version} avant ${CHANGELOG[i].version}`).toBeGreaterThan(0);
    }
  });
});
