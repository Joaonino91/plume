// « Quoi de neuf » : les nouveautés de chaque version publiée de Plume, dans une carte par-dessus la fenêtre.
// Montrée une fois après une mise à jour (popup), et à tout moment depuis les réglages.
// Tout est écrit dans l'app (fichiers de langue) : aucune connexion.
import { h } from '../lib/dom';
import { t } from '../lib/i18n';

/**
 * Versions publiées, de la plus récente à la plus ancienne, avec leur nombre de lignes
 * (clés `news.v<numéro sans les points>.<n>` dans les fichiers de langue). À compléter à chaque version.
 */
export const CHANGELOG: readonly { version: string; items: number }[] = [
  { version: '1.2.0', items: 2 },
  { version: '1.1.2', items: 3 },
  { version: '1.0.1', items: 3 },
];

/** Les clés de langue des nouveautés d'une version : `news.v120.1`, `news.v120.2`… */
export function newsKeys(version: string, items: number): string[] {
  const id = version.replaceAll('.', '');
  return Array.from({ length: items }, (_, i) => `news.v${id}.${i + 1}`);
}

function newsList(version: string, items: number): HTMLElement {
  return h('ul', null, ...newsKeys(version, items).map((key) => h('li', null, t(key))));
}

/**
 * Ouvre la carte par-dessus `view`. Le reste de la vue est inerte pendant ce temps : ni clic ni Entrée
 * ne peut agir derrière la carte (par exemple lancer Remplacer). OK ou Échap la ferment, puis `onClose`.
 * `showEarlier` : versions précédentes dépliées (depuis les réglages) ou repliées (après une mise à jour).
 */
export function openWhatsNew(view: HTMLElement, current: string, showEarlier: boolean, onClose: () => void): void {
  if (view.querySelector('.whats-new-overlay')) return;
  const latest = CHANGELOG.find((entry) => entry.version === current) ?? CHANGELOG[0];
  const earlier = CHANGELOG.filter((entry) => entry !== latest);
  const behind = [...view.children] as HTMLElement[];
  for (const element of behind) element.inert = true;

  const close = () => {
    overlay.remove();
    for (const element of behind) element.inert = false;
    onClose();
  };
  const ok = h('button', { type: 'button', class: 'btn btn-primary', onclick: close }, t('whatsNew.ok'));
  const history = earlier.length
    ? h(
        'details',
        { class: 'whats-new-earlier', open: showEarlier },
        h('summary', null, t('whatsNew.earlier')),
        ...earlier.flatMap((entry) => [h('h3', null, `Plume ${entry.version}`), newsList(entry.version, entry.items)]),
      )
    : null;
  const card = h(
    'div',
    { class: 'whats-new', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'whats-new-title' },
    h('h2', { id: 'whats-new-title' }, t('whatsNew.title', { version: latest.version })),
    newsList(latest.version, latest.items),
    history,
    ok,
  );
  const overlay = h('div', { class: 'whats-new-overlay' }, card);
  // Échap ferme la carte, pas Plume ni les réglages.
  overlay.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      close();
    }
  });
  view.append(overlay);
  window.setTimeout(() => ok.focus(), 0);
}
