// « Quoi de neuf » : les nouveautés de chaque version publiée de Plume, dans une carte par-dessus la fenêtre.
// Montrée une fois après une mise à jour (popup), et à tout moment depuis les réglages.
// Tout est écrit dans l'app (fichiers de langue) : aucune connexion.
import logoUrl from '../assets/plume-icone.svg';
import { h, icon, ICONS } from '../lib/dom';
import { t } from '../lib/i18n';

/**
 * Versions publiées, de la plus récente à la plus ancienne, avec leur nombre de lignes
 * (clés `news.v<numéro sans les points>.<n>` dans les fichiers de langue). À compléter à chaque version.
 * `teaser` : après la mise à jour vers cette version, une deuxième carte annonce la suite (clés `teaser.*`).
 */
export const CHANGELOG: readonly { version: string; items: number; teaser?: boolean }[] = [
  { version: '1.2.7', items: 1, teaser: true },
  { version: '1.2.6', items: 1, teaser: true },
  { version: '1.2.5', items: 2, teaser: true },
  { version: '1.2.0', items: 2 },
  { version: '1.1.2', items: 3 },
  { version: '1.0.1', items: 3 },
];

/** Les lignes de la carte qui annonce la suite (`teaser.*`). */
export const TEASER_ITEMS = ['teaser.item1', 'teaser.item2', 'teaser.item3'] as const;

/** Les clés de langue des nouveautés d'une version : `news.v120.1`, `news.v120.2`… */
export function newsKeys(version: string, items: number): string[] {
  const id = version.replaceAll('.', '');
  return Array.from({ length: items }, (_, i) => `news.v${id}.${i + 1}`);
}

/** La version installée a une carte qui annonce la suite (montrée aussi à la fin du premier lancement). */
export function hasTeaser(current: string): boolean {
  return CHANGELOG.some((entry) => entry.version === current && entry.teaser);
}

/** Compare deux numéros de version : négatif si `a` est plus ancien que `b`, 0 s'ils sont égaux. */
export function compareVersions(a: string, b: string): number {
  const [x, y] = [a, b].map((v) => v.split('.').map((n) => Number(n) || 0));
  for (let i = 0; i < 3; i++) {
    const diff = (x[i] ?? 0) - (y[i] ?? 0);
    if (diff) return diff;
  }
  return 0;
}

/**
 * La carte qui annonce la suite a déjà été montrée : la dernière version vue (`lastSeen`) en avait
 * une, ou en suivait une. Après une mise à jour de la 1.2.5 vers la 1.2.6, elle ne revient pas.
 */
export function teaserSeen(lastSeen: string): boolean {
  return CHANGELOG.some((entry) => entry.teaser && compareVersions(lastSeen, entry.version) >= 0);
}

function newsList(version: string, items: number): HTMLElement {
  return h('ul', null, ...newsKeys(version, items).map((key) => h('li', null, t(key))));
}

/**
 * Pose un voile par-dessus `view`, pour une carte à la fois. Le reste de la vue est inerte pendant ce
 * temps : ni clic ni Entrée ne peut agir derrière la carte (par exemple lancer Remplacer).
 * Échap ferme tout, puis `onClose`.
 */
function openOverlay(view: HTMLElement, onClose: () => void) {
  const behind = [...view.children] as HTMLElement[];
  for (const element of behind) element.inert = true;
  const overlay = h('div', { class: 'whats-new-overlay' });
  const close = () => {
    overlay.remove();
    for (const element of behind) element.inert = false;
    onClose();
  };
  // Échap ferme la carte, pas Plume ni les réglages.
  overlay.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      close();
    }
  });
  view.append(overlay);
  const show = (card: HTMLElement, focus: HTMLElement) => {
    overlay.replaceChildren(card);
    window.setTimeout(() => focus.focus(), 0);
  };
  return { close, show };
}

/** La carte qui annonce la suite : icône, titre et trois lignes. Son bouton appelle `done`. */
function teaserCard(done: () => void): [HTMLElement, HTMLElement] {
  const ok = h('button', { type: 'button', class: 'btn btn-primary', onclick: done }, t('teaser.ok'));
  const card = h(
    'div',
    { class: 'whats-new teaser', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'teaser-title' },
    h('img', { src: logoUrl, alt: '', width: 72, height: 72 }),
    h('p', { class: 'teaser-kicker' }, t('teaser.kicker')),
    h('h2', { id: 'teaser-title' }, t('teaser.title')),
    h('p', null, t('teaser.intro')),
    h('ul', { class: 'checks' }, ...TEASER_ITEMS.map((key) => h('li', null, icon(ICONS.check), h('span', null, t(key))))),
    ok,
  );
  return [card, ok];
}

/**
 * Ouvre la carte par-dessus `view`. OK ou Échap la ferment, puis `onClose`.
 * `showEarlier` : versions précédentes dépliées (depuis les réglages) ou repliées (après une mise à jour).
 * `withTeaser` : après une mise à jour, « Suivant » mène à la carte qui annonce la suite, si la version en a une.
 */
export function openWhatsNew(
  view: HTMLElement,
  current: string,
  showEarlier: boolean,
  onClose: () => void,
  withTeaser = false,
): void {
  if (view.querySelector('.whats-new-overlay')) return;
  const latest = CHANGELOG.find((entry) => entry.version === current) ?? CHANGELOG[0];
  const earlier = CHANGELOG.filter((entry) => entry !== latest);
  const { close, show } = openOverlay(view, onClose);
  const next = withTeaser && latest.teaser ? () => show(...teaserCard(close)) : close;
  const ok = h('button', { type: 'button', class: 'btn btn-primary', onclick: next }, t(next === close ? 'whatsNew.ok' : 'whatsNew.next'));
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
  show(card, ok);
}

/** Seulement la carte qui annonce la suite (à la fin du premier lancement). Son bouton ou Échap la ferment. */
export function openTeaser(view: HTMLElement, onClose: () => void): void {
  if (view.querySelector('.whats-new-overlay')) return;
  const { close, show } = openOverlay(view, onClose);
  show(...teaserCard(close));
}
