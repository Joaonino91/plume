// La popup : barre, « Ton texte », options du mode, résultat, boutons, barre d'état.
// Traduire et Réécrire avec l'IA au fil de l'eau, voir les changements, Copier, Remplacer et Relancer.
import logoUrl from '../assets/plume-icone.svg';
import { api, currentProvider, errorMessage, REWRITE_MODES, TRANSLATE_TARGETS, type AiEvent, type SharedText, type Tab } from '../lib/api';
import type { App } from '../lib/app';
import { diffWords } from '../lib/diff';
import { h, icon, iconButton, ICONS, spacer } from '../lib/dom';
import { IS_ANDROID, IS_MAC, t } from '../lib/i18n';
import { openWhatsNew, teaserSeen } from './whats-new';

/** Pause après la dernière frappe avant de relancer Plume (comme un traducteur en direct). */
const EDIT_DELAY_MS = 900;
/** Durée du « Copié » sur le bouton Copier. */
const COPIED_MS = 1400;
/** Android : temps de la petite animation de la carte qui se ferme (main.css). */
const SHEET_CLOSE_MS = 140;

/** Ce que la popup affiche, gardé quand elle est redessinée (retour des réglages, changement de langue). */
const popup = {
  started: false,
  tab: 'rewrite' as Tab,
  /** Un mode de `REWRITE_MODES`, ou « custom » avec la consigne libre. */
  mode: 'fix',
  instruction: '',
  text: '',
  /** Le résultat, tel que l'IA l'a écrit ou tel que l'utilisateur l'a retouché. */
  result: '',
  /** Le texte d'origine de ce résultat (pour « Voir les changements »). */
  resultSource: '',
  error: null as string | null,
  busy: false,
  /** Le texte attend un clic sur Lancer (texte long, ou lancement automatique désactivé). */
  waiting: false,
  /**
   * Après Ctrl + C + C, quand le résultat est prêt et que l'utilisateur n'a rien tapé,
   * Plume place le curseur sur Remplacer : il suffit d'appuyer sur Entrée.
   */
  focusReplace: false,
  /**
   * Remplacer est proposé. Toujours sur ordinateur ; sur Android, seulement quand l'app d'origine
   * attend le résultat (texte modifiable sélectionné, puis « Plume » dans le menu).
   */
  canReplace: !IS_ANDROID,
  /**
   * Android : Plume s'affiche en carte en bas de l'écran, par-dessus l'app d'où vient le texte
   * (« Traduire avec Plume », « Corriger avec Plume » ou Partager). « Plus d'options » ouvre la popup complète.
   */
  sheet: false,
  /** Traduire en Auto : la langue choisie par Plume pour le dernier résultat, affichée à côté de « Auto ». */
  autoTarget: null as string | null,
  /** Numéro de la demande en cours : les réponses d'une demande plus ancienne sont ignorées. */
  job: Date.now(),
};

/** « Auto », puis la langue choisie par Plume quand elle est connue : « Auto · Anglais ». */
function autoLabel(): string {
  return popup.autoTarget ? `${t('lang.auto')} · ${t(`lang.${popup.autoTarget}`)}` : t('lang.auto');
}
let editTimer: number | undefined;
let copiedTimer: number | undefined;

/** Ce qui déclenche Plume : l'ouverture, une frappe, un changement d'onglet/mode/langue, ou un clic sur Relancer. */
type Trigger = 'open' | 'edit' | 'change' | 'force';

export function renderPopup(app: App): HTMLElement {
  const settings = app.snap.settings;
  if (!popup.started) {
    popup.started = true;
    popup.tab = settings.lastTab;
    popup.mode = settings.rewriteMode;
  }
  if (popup.sheet) return renderSheet(app);

  // Barre du haut
  const tabButtons = (['translate', 'rewrite'] as const).map((id) =>
    h('button', { type: 'button', role: 'tab', class: 'tab', 'data-tab': id, onclick: () => selectTab(id) }, t(`popup.tab.${id}`)),
  );
  const bar = h(
    'header',
    { class: 'bar', 'data-tauri-drag-region': true },
    h(
      'div',
      { class: 'brand', 'data-tauri-drag-region': true },
      h('img', { src: logoUrl, alt: '', draggable: 'false', 'data-tauri-drag-region': true }),
      h('span', { class: 'brand-name', 'data-tauri-drag-region': true }, 'Plume'),
    ),
    h('div', { class: 'tabs', role: 'tablist' }, ...tabButtons),
    spacer(),
    iconButton(ICONS.gear, t('popup.settings'), () => app.go('settings')),
    iconButton(ICONS.close, t('popup.hide'), () => void api.hideWindow()),
  );

  // Ton texte
  const source = h('textarea', {
    class: 'source-input',
    spellcheck: 'false',
    placeholder: t('popup.sourcePlaceholder'),
    'aria-label': t('popup.source'),
    value: popup.text,
  });
  const count = h('span', { class: 'count', id: 'popup-count' });
  source.addEventListener('input', () => {
    popup.text = source.value;
    updateCount();
    window.clearTimeout(editTimer);
    editTimer = window.setTimeout(() => run(app, 'edit'), EDIT_DELAY_MS);
  });
  const sourceZone = h(
    'section',
    { class: 'zone-source' },
    h('div', { class: 'label-row' }, h('span', { class: 'label-strong' }, t('popup.source')), spacer(), count),
    source,
  );

  // Options du mode
  const options = h('div', { class: 'options' });

  // Résultat
  const resultLabel = h('span', { class: 'label-strong' });
  const changesToggle = h(
    'label',
    { class: 'toggle' },
    h('input', {
      type: 'checkbox',
      checked: settings.showChanges,
      onchange: (event: Event) => {
        void app.update({ showChanges: (event.target as HTMLInputElement).checked });
        renderResult(app);
      },
    }),
    t('popup.showChanges'),
  );
  const result = h('div', {
    class: 'result-text',
    id: 'popup-result',
    'data-placeholder': t('popup.result.placeholder'),
    'aria-label': t('popup.result.placeholder'),
    'aria-live': 'polite',
  });
  // Le résultat se retouche à la main avant de le copier (sauf pendant l'affichage des changements).
  result.addEventListener('input', () => {
    popup.result = result.innerText.replace(/\n$/, '');
    updateActions();
  });
  const resultZone = h(
    'section',
    { class: 'zone-result', id: 'popup-result-zone' },
    h('div', { class: 'ink', 'aria-hidden': 'true' }),
    h('div', { class: 'label-row' }, resultLabel, spacer(), changesToggle),
    result,
  );

  // Boutons
  const runButton = h('button', { type: 'button', class: 'btn', id: 'popup-run', title: t('popup.retryHint'), onclick: () => run(app, 'force') });
  const copyButton = h('button', { type: 'button', class: 'btn', id: 'popup-copy', onclick: () => copyResult(app) }, icon(ICONS.copy), t('popup.copy'));
  const replaceButton = h(
    'button',
    { type: 'button', class: 'btn btn-primary', id: 'popup-replace', title: t('popup.replaceHint'), hidden: !popup.canReplace, onclick: () => replaceResult(app) },
    t('popup.replace'),
    h('span', { class: 'kbd', 'aria-hidden': 'true' }, '↵'),
  );
  // Android : Partager ouvre le menu Partager du téléphone avec le résultat.
  const shareButton = IS_ANDROID ? shareResultButton(app) : null;
  const actions = h('div', { class: 'actions' }, runButton, spacer(), copyButton, shareButton, replaceButton);

  const updateBanner = newVersionBanner(app);

  // Barre d'état
  const status = h('footer', { class: 'status', id: 'popup-status' }, h('i', { class: 'dot' }), h('span'));

  function selectTab(next: Tab) {
    const changed = next !== popup.tab;
    popup.tab = next;
    for (const button of tabButtons) button.setAttribute('aria-selected', String(button.dataset.tab === popup.tab));
    resultLabel.textContent = t(popup.tab === 'translate' ? 'popup.result.translate' : 'popup.result.rewrite');
    changesToggle.hidden = popup.tab !== 'rewrite';
    renderOptions(app, options, true);
    if (app.snap.settings.lastTab !== popup.tab) void app.update({ lastTab: popup.tab });
    if (changed) run(app, 'change');
  }

  selectTab(popup.tab);
  const view = h('div', { class: 'view popup' }, bar, updateBanner, sourceZone, options, resultZone, actions, status);
  showWhatsNew(app, view);
  // Ctrl + Entrée (⌘ + Entrée sur Mac) : relancer.
  view.addEventListener('keydown', (event) => {
    if (event.key === 'Enter' && (event.ctrlKey || (IS_MAC && event.metaKey))) {
      event.preventDefault();
      run(app, 'force');
    }
  });
  // Dès que l'utilisateur tape quelque part, Plume ne déplace plus le curseur sur Remplacer.
  view.addEventListener('input', () => (popup.focusReplace = false));
  refresh(app, view);
  return view;
}

/**
 * Les options du mode : la langue cible en Traduire, les modes en Réécrire.
 * `withCustom` : avec le champ « Ou dis-moi quoi faire… » (pas dans la carte d'Android, faute de place).
 */
function renderOptions(app: App, options: HTMLElement, withCustom: boolean): void {
  if (popup.tab === 'translate') {
    const select = h(
      'select',
      {
        class: 'select',
        'aria-label': t('popup.translateTo'),
        onchange: (event: Event) => {
          void app.update({ translateTarget: (event.target as HTMLSelectElement).value });
          run(app, 'change');
        },
      },
      ...TRANSLATE_TARGETS.map((code) => h('option', { value: code }, code === 'auto' ? autoLabel() : t(`lang.${code}`))),
    );
    select.value = app.snap.settings.translateTarget;
    options.replaceChildren(h('span', { class: 'options-label' }, t('popup.translateTo')), select);
    return;
  }
  const custom = withCustom
    ? h('input', {
        type: 'text',
        class: 'custom-input',
        placeholder: t('popup.mode.customPlaceholder'),
        'aria-label': t('popup.mode.customPlaceholder'),
        value: popup.mode === 'custom' ? popup.instruction : '',
      })
    : null;
  const chips = REWRITE_MODES.map((mode) => {
    const chip = h(
      'button',
      {
        type: 'button',
        class: 'chip',
        'aria-pressed': String(popup.mode === mode),
        onclick: () => {
          popup.mode = mode;
          popup.instruction = '';
          if (custom) custom.value = '';
          for (const other of chips) other.setAttribute('aria-pressed', String(other === chip));
          void app.update({ rewriteMode: mode });
          run(app, 'change');
        },
      },
      t(`popup.mode.${mode}`),
    );
    return chip;
  });
  // Consigne libre : Entrée pour lancer.
  custom?.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter' || !custom.value.trim()) return;
    event.preventDefault();
    popup.mode = 'custom';
    popup.instruction = custom.value.trim();
    for (const chip of chips) chip.setAttribute('aria-pressed', 'false');
    run(app, 'force');
  });
  options.replaceChildren(...chips, ...(custom ? [custom] : []));
}

/**
 * Android : la carte en bas de l'écran, par-dessus l'app d'où vient le texte, qui reste visible
 * derrière un voile. Onglets, options du mode, résultat et boutons. Toucher le voile ferme Plume,
 * « Plus d'options » ouvre la popup complète (texte d'origine, consigne libre, réglages).
 */
function renderSheet(app: App): HTMLElement {
  const tabButtons = (['translate', 'rewrite'] as const).map((id) =>
    h('button', { type: 'button', role: 'tab', class: 'tab', 'data-tab': id, 'aria-selected': String(id === popup.tab), onclick: () => selectTab(id) }, t(`popup.tab.${id}`)),
  );
  const head = h(
    'header',
    { class: 'sheet-head' },
    h('img', { class: 'sheet-logo', src: logoUrl, alt: '', draggable: 'false' }),
    h('div', { class: 'tabs', role: 'tablist' }, ...tabButtons),
    h('div', { class: 'spacer' }),
    iconButton(ICONS.expand, t('sheet.more'), () => expandSheet(app)),
    iconButton(ICONS.close, t('popup.hide'), closeSheet),
  );
  const options = h('div', { class: 'options sheet-options' });
  const result = h('div', {
    class: 'result-text',
    id: 'popup-result',
    'data-placeholder': t('popup.result.placeholder'),
    'aria-label': t('popup.result.placeholder'),
    'aria-live': 'polite',
  });
  const resultZone = h('section', { class: 'zone-result', id: 'popup-result-zone' }, h('div', { class: 'ink', 'aria-hidden': 'true' }), result);
  // La barre d'état ne s'affiche ici que pour une alerte (texte long, Remplacer impossible…).
  const status = h('footer', { class: 'status sheet-status', id: 'popup-status' }, h('i', { class: 'dot' }), h('span'));
  const runButton = h('button', { type: 'button', class: 'btn sheet-run', id: 'popup-run', onclick: () => run(app, 'force') });
  const copyButton = h('button', { type: 'button', class: 'btn', id: 'popup-copy', onclick: () => copyResult(app) }, icon(ICONS.copy), t('popup.copy'));
  const replaceButton = h(
    'button',
    { type: 'button', class: 'btn btn-primary sheet-replace', id: 'popup-replace', hidden: !popup.canReplace, onclick: () => replaceResult(app) },
    t('popup.replace'),
  );
  const sheet = h(
    'section',
    { class: 'sheet', role: 'dialog', 'aria-label': 'Plume' },
    head,
    newVersionBanner(app),
    options,
    resultZone,
    status,
    h('div', { class: 'sheet-actions' }, runButton, copyButton, shareResultButton(app)),
    replaceButton,
  );
  const view = h('div', { class: 'view popup sheet-view' }, h('div', { class: 'sheet-scrim', onclick: closeSheet }), sheet);

  function selectTab(next: Tab) {
    const changed = next !== popup.tab;
    popup.tab = next;
    for (const button of tabButtons) button.setAttribute('aria-selected', String(button.dataset.tab === popup.tab));
    renderOptions(app, options, false);
    if (app.snap.settings.lastTab !== popup.tab) void app.update({ lastTab: popup.tab });
    if (changed) run(app, 'change');
  }

  renderOptions(app, options, false);
  refresh(app, view);
  return view;
}

/** Android : la carte est affichée (et pas la popup complète). */
export function isSheetOpen(): boolean {
  return popup.sheet;
}

/** Android : ferme la carte et revient à l'app d'origine, après une courte animation. */
function closeSheet(): void {
  document.documentElement.classList.add('sheet-closing');
  window.setTimeout(() => void api.hideWindow(), SHEET_CLOSE_MS);
}

/** Android : « Plus d'options » agrandit la carte en popup complète, avec le texte et le résultat. */
function expandSheet(app: App): void {
  popup.sheet = false;
  app.rerender();
}

/** Android : un texte reçu d'une autre app s'ouvre dans la carte (si elle n'y est pas déjà), puis Plume le traite. */
export function openSharedText(app: App, shared: SharedText): void {
  if (!popup.sheet || popup.text !== shared.text) {
    prepareSharedText(app, shared);
    app.rerender();
  }
  run(app, 'open');
}

/**
 * Android : prépare la carte pour un texte reçu d'une autre app, sans encore l'envoyer à l'IA.
 * Au démarrage, la carte s'affiche ainsi d'emblée, sans passer par la popup complète.
 * « Traduire avec Plume » ouvre Traduire, « Corriger avec Plume » Réécrire en Corriger.
 * Partager suit l'onglet choisi dans les réglages, comme Ctrl + C + C sur ordinateur.
 */
export function prepareSharedText(app: App, shared: SharedText): void {
  const settings = app.snap.settings;
  if (!popup.started) {
    popup.started = true;
    popup.tab = settings.lastTab;
    popup.mode = settings.rewriteMode;
  }
  if (shared.action === 'translate') {
    popup.tab = 'translate';
  } else if (shared.action === 'fix') {
    popup.tab = 'rewrite';
    popup.mode = 'fix';
    popup.instruction = '';
  } else if (settings.openTab !== 'last') {
    popup.tab = settings.openTab;
  }
  popup.sheet = true;
  popup.canReplace = shared.canReplace;
  popup.text = shared.text;
  popup.focusReplace = false;
}

/** Android : le bouton Partager (menu Partager du téléphone, avec le résultat). */
function shareResultButton(app: App): HTMLButtonElement {
  return h('button', { type: 'button', class: 'btn', id: 'popup-share', onclick: () => shareResult(app) }, icon(ICONS.share), t('popup.share'));
}

function shareResult(app: App): void {
  if (popup.busy || !popup.result.trim()) return;
  api.shareResult(popup.result).catch((error: unknown) => setStatus(errorMessage(error, currentProvider(app.snap).vendor), true));
}

/** Remet à jour ce qui dépend de l'état de la popup, sans la redessiner. */
function refresh(app: App, root: ParentNode = document): void {
  updateCount(root);
  setBusy(popup.busy, root);
  renderResult(app, root);
  updateRunButton(root);
  updateActions(root);
  updatePopupUpdate(app, root);
  if (popup.error) setStatus(popup.error, true, root);
  else if (popup.waiting && popup.text.length > app.snap.settings.autoRunLimit) {
    setStatus(t('info.longText', { n: popup.text.length }), true, root);
  } else updatePopupStatus(app, root);
}

function updateCount(root: ParentNode = document): void {
  const count = root.querySelector('#popup-count');
  if (count) count.textContent = t('popup.chars', { n: popup.text.length });
}

/**
 * Affiche le résultat : au fil de l'eau pendant que Plume écrit, puis modifiable à la main.
 * En Réécrire avec « Voir les changements », les ajouts sont surlignés et les suppressions barrées
 * (pas modifiable pendant ce temps-là).
 */
function renderResult(app: App, root: ParentNode = document): void {
  const result = root.querySelector<HTMLElement>('#popup-result');
  if (!result) return;
  const showError = Boolean(popup.error) && !popup.result;
  result.classList.toggle('err', showError);
  if (showError) {
    result.textContent = popup.error;
    result.contentEditable = 'false';
    return;
  }
  const showChanges = popup.tab === 'rewrite' && app.snap.settings.showChanges && !popup.busy && Boolean(popup.result);
  const segments = showChanges ? diffWords(popup.resultSource, popup.result) : null;
  if (segments) {
    result.replaceChildren(...segments.map((s) => (s.kind === 'same' ? document.createTextNode(s.text) : h(s.kind, null, s.text))));
    result.contentEditable = 'false';
    return;
  }
  result.textContent = popup.result;
  // Dans la carte d'Android, pas de clavier qui s'ouvre au moindre toucher : on retouche le résultat
  // dans la popup complète (« Plus d'options »).
  result.contentEditable = popup.busy || !popup.result || popup.sheet ? 'false' : 'plaintext-only';
}

/** Copier, Partager et Remplacer ne servent que quand un résultat est prêt. */
function updateActions(root: ParentNode = document): void {
  const ready = !popup.busy && popup.result.trim() !== '';
  for (const id of ['#popup-copy', '#popup-share', '#popup-replace']) {
    const button = root.querySelector<HTMLButtonElement>(id);
    if (button) button.disabled = !ready;
  }
}

/** Copier : le résultat va dans le presse-papiers, Plume reste ouvert. */
function copyResult(app: App): void {
  if (popup.busy || !popup.result.trim()) return;
  api
    .copyResult(popup.result)
    .then(() => {
      const button = document.querySelector('#popup-copy');
      if (!button) return;
      button.replaceChildren(icon(ICONS.check), t('popup.copied'));
      window.clearTimeout(copiedTimer);
      copiedTimer = window.setTimeout(() => button.replaceChildren(icon(ICONS.copy), t('popup.copy')), COPIED_MS);
    })
    .catch((error: unknown) => setStatus(errorMessage(error, currentProvider(app.snap).vendor), true));
}

/**
 * Remplacer : Plume se cache et recolle le résultat à la place du texte d'origine.
 * Si c'est impossible (app en administrateur, pas d'app d'origine), le résultat est copié et Plume le dit.
 */
function replaceResult(app: App): void {
  if (popup.busy || !popup.result.trim()) return;
  api.replaceResult(popup.result).catch((error: unknown) => setStatus(errorMessage(error, currentProvider(app.snap).vendor), true));
}

function setBusy(busy: boolean, root: ParentNode = document): void {
  popup.busy = busy;
  root.querySelector('#popup-result-zone')?.classList.toggle('busy', busy);
}

function updateRunButton(root: ParentNode = document): void {
  const button = root.querySelector('#popup-run');
  if (!button) return;
  const label = t(popup.waiting ? 'popup.run' : 'popup.retry');
  // Dans la carte d'Android, Relancer n'est qu'une icône ; « Lancer » (texte long) garde son libellé.
  button.classList.toggle('waiting', popup.waiting);
  button.setAttribute('aria-label', label);
  button.replaceChildren(icon(ICONS.retry), h('span', { class: 'btn-label' }, label));
}

/** Met à jour la barre d'état (détection active ou en pause) sans redessiner la popup. */
export function updatePopupStatus(app: App, root: ParentNode = document): void {
  setStatus(t(app.snap.paused ? 'popup.status.paused' : 'popup.status.ready'), app.snap.paused, root);
}

function setStatus(message: string, warning: boolean, root: ParentNode = document): void {
  const status = root.querySelector('#popup-status');
  if (!status) return;
  status.querySelector('.dot')?.classList.toggle('paused', warning);
  const text = status.querySelector(':scope > span');
  if (text) text.textContent = message;
}

/**
 * Nouvelle version de Plume publiée : un bandeau sous la barre du haut (sous les onglets de la carte,
 * sur Android). La croix le masque jusqu'à la version suivante. Pas de jaune (réservé à l'icône,
 * au bouton principal et au diff). Sur Android, « Télécharger » télécharge l'APK (update.rs).
 */
function newVersionBanner(app: App): HTMLElement {
  return h(
    'div',
    { class: 'update-banner', id: 'popup-update', role: 'status', hidden: true },
    h('i', { class: 'dot', 'aria-hidden': 'true' }),
    h('span', { class: 'update-text' }),
    h('button', { type: 'button', class: 'btn btn-small', onclick: () => void api.openUpdatePage() }, icon(ICONS.external), t('settings.update.download')),
    iconButton(ICONS.close, t('popup.updateHide'), () => {
      void app.update({ updateDismissed: app.snap.update ?? '' });
      updatePopupUpdate(app);
    }),
  );
}

/** Affiche ou cache le bandeau « Plume 1.3.0 est disponible », sauf pour une version déjà masquée. */
export function updatePopupUpdate(app: App, root: ParentNode = document): void {
  const banner = root.querySelector<HTMLElement>('#popup-update');
  if (!banner) return;
  const version = app.snap.update;
  const show = Boolean(version) && version !== app.snap.settings.updateDismissed;
  banner.hidden = !show;
  const text = banner.querySelector('.update-text');
  if (text) text.textContent = show && version ? t('popup.update', { version }) : '';
}

/**
 * « Quoi de neuf » : après une mise à jour, une carte par-dessus la popup, jusqu'au clic sur OK.
 * Rien après une nouvelle installation (le premier lancement note la version installée).
 * Les versions précédentes restent repliées sous la liste, et une deuxième carte peut annoncer la suite
 * (voir `whats-new.ts`).
 */
function showWhatsNew(app: App, view: HTMLElement): void {
  const { settings, version } = app.snap;
  if (!settings.onboardingDone || settings.lastSeenVersion === version) return;
  openWhatsNew(
    view,
    version,
    false,
    () => {
      void app.update({ lastSeenVersion: version });
      focusPopup();
    },
    !teaserSeen(settings.lastSeenVersion),
  );
}

/**
 * Envoie le texte à l'IA. Garde-fous : sans lancement automatique, ou au-delà du seuil
 * (5 000 caractères par défaut), rien ne part tout seul : il faut cliquer sur Lancer.
 */
function run(app: App, trigger: Trigger): void {
  window.clearTimeout(editTimer);
  const settings = app.snap.settings;
  const text = popup.text;
  popup.error = null;

  if (!text.trim()) {
    popup.job += 1;
    popup.result = '';
    popup.waiting = false;
    void api.cancelAi();
    setBusy(false);
    refresh(app);
    return;
  }
  const automatic = trigger === 'open' || trigger === 'edit';
  if (trigger !== 'force' && ((automatic && !settings.autoRun) || text.length > settings.autoRunLimit)) {
    popup.waiting = true;
    refresh(app);
    return;
  }

  popup.waiting = false;
  popup.job += 1;
  const id = popup.job;
  popup.result = '';
  popup.resultSource = text;
  setBusy(true);
  refresh(app);
  setStatus(t('popup.status.writing'), false);
  api
    .runAi({
      id,
      tab: popup.tab,
      target: settings.translateTarget,
      mode: popup.mode,
      instruction: popup.mode === 'custom' ? popup.instruction : null,
      text,
    })
    .catch((error: unknown) => handleAiEvent(app, { id, kind: 'error', text: null, error }));
}

/** Réponse de l'IA : un morceau, la fin ou une erreur. */
export function handleAiEvent(app: App, event: AiEvent): void {
  if (event.id !== popup.job) return; // réponse d'une demande remplacée entre-temps
  popup.result = event.text ?? '';
  if (event.autoTarget && event.autoTarget !== popup.autoTarget) {
    popup.autoTarget = event.autoTarget;
    const option = document.querySelector<HTMLOptionElement>('.options option[value="auto"]');
    if (option) option.textContent = autoLabel();
  }
  if (event.kind === 'chunk') {
    renderResult(app);
    return;
  }
  setBusy(false);
  popup.error = event.kind === 'error' ? errorMessage(event.error, currentProvider(app.snap).vendor) : null;
  refresh(app);
  // Résultat prêt après Ctrl + C + C, sans que l'utilisateur ait tapé : Entrée suffit pour remplacer.
  if (popup.focusReplace && event.kind === 'done' && popup.result.trim()) {
    document.querySelector<HTMLButtonElement>('#popup-replace')?.focus();
  }
  popup.focusReplace = false;
}

/**
 * Met dans « Ton texte » ce que Ctrl + C + C vient de capturer, puis lance Plume.
 * `null` : rien n'était sélectionné, on le dit dans la barre d'état.
 * `canReplace` (Android) : l'app d'origine attend le résultat, Remplacer est proposé.
 * `isPrivate` : le texte copié était marqué « à ne pas garder » (un mot de passe), Plume ne l'a pas lu.
 */
export function loadCapturedText(app: App, text: string | null, canReplace = true, isPrivate = false): void {
  // Onglet choisi dans les réglages (Traduire par défaut), sauf « le dernier utilisé ».
  const wanted = app.snap.settings.openTab;
  if (wanted !== 'last' && popup.tab !== wanted) {
    popup.tab = wanted;
    app.rerender();
  }
  popup.canReplace = canReplace;
  const replaceButton = document.querySelector<HTMLButtonElement>('#popup-replace');
  if (replaceButton) replaceButton.hidden = !canReplace;
  const source = document.querySelector<HTMLTextAreaElement>('.source-input');
  if (!source) return;
  popup.text = text ?? '';
  source.value = popup.text;
  // Sur Android, pas de clavier qui s'ouvre tout seul par-dessus le résultat.
  if (!IS_ANDROID) {
    source.focus();
    source.setSelectionRange(0, 0);
  }
  source.scrollTop = 0;
  popup.focusReplace = text !== null;
  if (text === null) {
    popup.job += 1;
    popup.result = '';
    popup.waiting = false;
    popup.error = null;
    void api.cancelAi();
    setBusy(false);
    refresh(app);
    setStatus(t(isPrivate ? 'error.privateClipboard' : 'error.emptyClipboard'), true);
    return;
  }
  run(app, 'open');
}

/** Remplacer n'a rien collé : l'app d'origine n'est pas revenue au premier plan. Le résultat est copié. */
export function showReplaceFailed(): void {
  setStatus(t('error.notInFront'), true);
}

/** Place le curseur dans « Ton texte » quand la popup s'affiche. */
export function focusPopup(): void {
  // « Quoi de neuf » affiché : le curseur reste sur son bouton OK.
  const whatsNewButton = document.querySelector<HTMLButtonElement>('.whats-new .btn');
  if (whatsNewButton) {
    whatsNewButton.focus();
    return;
  }
  // Sur Android, le clavier ne s'ouvre que quand on touche « Ton texte ».
  if (!IS_ANDROID) document.querySelector<HTMLTextAreaElement>('.source-input')?.focus();
}
