// Autorisations de macOS : « Surveillance de l'entrée » pour ⌘ + C + C, « Accessibilité » pour Remplacer.
// Ce bloc n'existe que sur Mac (premier lancement et réglages). Windows ne demande rien de tel.
import { invoke } from '@tauri-apps/api/core';

import { h } from '../lib/dom';
import { IS_MAC, t } from '../lib/i18n';

interface MacPermissions {
  input: boolean;
  accessibility: boolean;
}
type Kind = keyof MacPermissions;

const KINDS: Kind[] = ['input', 'accessibility'];
/** L'utilisateur donne les autorisations dans Réglages Système : Plume regarde où il en est. */
const REFRESH_MS = 1500;

/** Le bloc des autorisations, ou `null` hors Mac. */
export function permissionsCard(): HTMLElement | null {
  if (!IS_MAC) return null;

  const rows = KINDS.map((kind) => {
    const granted = h('p', { class: 'msg', 'data-kind': 'ok', hidden: true }, t('permissions.granted'));
    const allow = h(
      'button',
      { type: 'button', class: 'btn btn-inline', onclick: () => void invoke('allow_mac_permission', { kind }) },
      t('permissions.allow'),
    );
    const element = h(
      'div',
      { class: 'permission' },
      h('p', { class: 'body-text' }, h('strong', null, t(`permissions.${kind}`))),
      h('p', { class: 'hint' }, t(`permissions.${kind}Why`)),
      granted,
      allow,
    );
    return { kind, granted, allow, element };
  });

  const card = h(
    'section',
    { class: 'card' },
    h('h2', null, t('permissions.title')),
    h('p', { class: 'body-text' }, t('permissions.intro')),
    ...rows.map((row) => row.element),
    h('p', { class: 'hint' }, t('permissions.hint')),
  );

  async function refresh() {
    try {
      const status = await invoke<MacPermissions>('mac_permissions');
      for (const row of rows) {
        row.granted.hidden = !status[row.kind];
        row.allow.hidden = status[row.kind];
      }
    } catch {
      // Rien à afficher : on réessaie au prochain tour.
    }
  }

  void refresh();
  const timer = window.setInterval(() => {
    if (card.isConnected) card.dataset.shown = 'yes';
    // Le bloc a quitté l'écran (autre vue) : on arrête de demander.
    else if (card.dataset.shown) return window.clearInterval(timer);
    // Fenêtre cachée : rien à mettre à jour, Plume reste au repos.
    if (!document.hidden) void refresh();
  }, REFRESH_MS);
  return card;
}
