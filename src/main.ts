import './styles/main.css';

import { api, onAi, onCapture, onPaused, onReplaceFailed, onUpdate, onView, type AppSnapshot, type SharedText, type View } from './lib/api';
import type { App } from './lib/app';
import { IS_ANDROID, IS_MAC, setLang } from './lib/i18n';
import { applyAppearance } from './lib/theme';
import { renderOnboarding } from './views/onboarding';
import {
  focusPopup,
  handleAiEvent,
  isSheetOpen,
  loadCapturedText,
  openSharedText,
  prepareSharedText,
  renderPopup,
  showReplaceFailed,
  updatePopupStatus,
  updatePopupUpdate,
} from './views/popup';
import { renderSettings } from './views/settings';

const root = document.getElementById('app') as HTMLElement;

let snap: AppSnapshot;
let view: View = 'popup';
/** Vue où revenir en fermant les réglages. `null` : ouverts depuis la zone de notification, on masque Plume. */
let settingsReturn: View | null = null;
/** Les enregistrements de réglages passent l'un après l'autre, jamais dans le désordre. */
let saving: Promise<unknown> = Promise.resolve();
/** Android : texte reçu d'une autre app, mis dans la popup dès qu'une clé est enregistrée. */
let shared: SharedText | null = null;

function applyGlobal(): void {
  setLang(snap.uiLang);
  applyAppearance(snap.settings.theme, snap.settings.accent, snap.settings.backdrop);
  // Android : toujours plein écran, sans les coins arrondis de la fenêtre de Windows.
  document.documentElement.dataset.window = IS_ANDROID ? 'native' : snap.windowStyleActive;
  document.documentElement.classList.toggle('android', IS_ANDROID);
  paintAndroidScreen();
}

function render(keepScroll = false): void {
  const scroll = keepScroll ? (root.querySelector('[data-scroll]')?.scrollTop ?? 0) : 0;
  const el = view === 'onboarding' ? renderOnboarding(app) : view === 'settings' ? renderSettings(app) : renderPopup(app);
  // Android : la carte en bas de l'écran laisse voir l'app d'origine (page transparente, voir main.css).
  document.documentElement.classList.toggle('sheet-open', view === 'popup' && isSheetOpen());
  root.replaceChildren(el);
  const area = root.querySelector('[data-scroll]');
  if (area) area.scrollTop = scroll;
  if (view === 'popup') focusPopup();
  paintAndroidScreen();
}

/** Le voile autour de la carte : noir à 32 %, comme `.sheet-scrim` dans main.css (#AARRGGBB d'Android). */
const SHEET_SCRIM = '#52000000';
let paintedColor: string | null = null;

/**
 * Android : les bandes derrière les barres du téléphone (heure, navigation) sont hors de la page.
 * Autour de la carte, elles prennent le voile ; ailleurs, le fond de Plume.
 */
function paintAndroidScreen(): void {
  if (!IS_ANDROID) return;
  const sheet = view === 'popup' && isSheetOpen();
  const color = sheet ? SHEET_SCRIM : getComputedStyle(document.documentElement).getPropertyValue('--bg').trim() || null;
  if (color === paintedColor) return;
  paintedColor = color;
  void api.paintScreen(color).catch(() => undefined);
}

/** Android : le texte reçu du menu de sélection ou de Partager s'ouvre dans la carte, puis Plume le traite. */
function deliverShared(): void {
  if (!shared || view !== 'popup' || !snap.key.saved) return;
  const received = shared;
  shared = null;
  openSharedText(app, received);
}

const app: App = {
  get snap() {
    return snap;
  },
  go(next) {
    if (next === 'settings' && view !== 'settings') settingsReturn = view === 'popup' ? 'popup' : null;
    view = snap.key.saved ? next : 'onboarding';
    void api.setView(view);
    render();
    deliverShared();
  },
  closeSettings() {
    if (settingsReturn) app.go(settingsReturn);
    else void api.hideWindow();
  },
  setSnapshot(next) {
    const languageChanged = next.uiLang !== snap.uiLang;
    snap = next;
    applyGlobal();
    // La langue change tout de suite, sans redémarrer.
    if (languageChanged) render(true);
  },
  rerender() {
    render(true);
  },
  update(patch) {
    const settings = { ...snap.settings, ...patch };
    snap = { ...snap, settings };
    applyAppearance(settings.theme, settings.accent, settings.backdrop);
    const run = saving.then(() => api.saveSettings(settings)).then((next) => app.setSnapshot(next));
    saving = run.catch(() => undefined);
    return run;
  },
};

function installKeyboard(): void {
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && !event.defaultPrevented) {
      event.preventDefault();
      if (view === 'settings') app.closeSettings();
      else void api.hideWindow();
      return;
    }
    // Pas de rechargement, d'impression ni de recherche du moteur web : Plume n'est pas une page web.
    const key = event.key.toLowerCase();
    const blockedWithCtrl = ['r', 'p', 'f', 'g', 'j', 'u', 's', 'o', 'n'];
    if (event.key === 'F5' || event.key === 'F3' || event.key === 'F7' || ((event.ctrlKey || (IS_MAC && event.metaKey)) && !event.shiftKey && blockedWithCtrl.includes(key))) {
      event.preventDefault();
    }
  });
  // Pas de menu du clic droit du moteur web, sauf dans les champs de texte (couper, copier, coller).
  document.addEventListener('contextmenu', (event) => {
    const target = event.target as Element | null;
    if (!target?.closest('input, textarea, [contenteditable="true"], [contenteditable="plaintext-only"]')) event.preventDefault();
  });
}

async function boot(): Promise<void> {
  snap = await api.getAppState();
  view = snap.key.saved ? snap.view : 'onboarding';
  // Android : le texte reçu d'une autre app est lu avant le premier affichage, pour que la carte
  // s'affiche d'emblée. Il part à l'IA plus bas, une fois Plume prêt à recevoir sa réponse.
  if (IS_ANDROID) {
    shared = await api.takeSharedText().catch(() => null);
    if (shared && view === 'popup') prepareSharedText(app, shared);
  }
  applyGlobal();
  render();
  installKeyboard();

  await onView(async (next) => {
    snap = await api.getAppState();
    applyGlobal();
    if (next === 'settings') {
      if (view !== 'settings') settingsReturn = null;
      view = snap.key.saved ? 'settings' : 'onboarding';
      void api.setView(view);
      render();
    } else if (next !== view) {
      app.go(next);
    } else if (view === 'popup') {
      // Déjà sur la bonne vue : on garde ce qui est affiché (texte en cours, étape du premier lancement).
      focusPopup();
    }
  });
  await onPaused((paused) => {
    snap = { ...snap, paused };
    updatePopupStatus(app);
  });
  // Nouvelle version de Plume trouvée sur GitHub : un lien discret dans la barre d'état de la popup.
  // Les réglages ne sont pas redessinés (ça ferait perdre une saisie en cours) : ils l'affichent à la prochaine ouverture.
  await onUpdate((update) => {
    snap = { ...snap, update };
    updatePopupUpdate(app);
  });
  // Ctrl + C + C : le Rust a lu la sélection et ouvre la popup. On y met le texte.
  await onCapture((captured) => {
    if (!snap.key.saved) return;
    if (view !== 'popup') {
      view = 'popup';
      render();
    }
    loadCapturedText(app, captured.text, true, captured.private ?? false);
  });
  // Remplacer : l'app d'origine n'est pas revenue au premier plan, le Rust rouvre la popup.
  await onReplaceFailed(() => {
    if (view !== 'popup') return;
    showReplaceFailed();
  });
  // Réponse de l'IA au fil de l'eau.
  await onAi((event) => handleAiEvent(app, event));
  // Android : le texte reçu d'une autre app part à l'IA, maintenant que Plume peut recevoir sa réponse.
  deliverShared();
}

/**
 * Hors de Plume (navigateur, `npm run dev`), l'interface tourne en mode démo, avec un faux cœur Rust.
 * `import.meta.env.DEV` est faux dans l'app publiée : le mode démo n'y est même pas inclus.
 */
async function start(): Promise<void> {
  let afterBoot: (() => void) | undefined;
  if (import.meta.env.DEV && !('__TAURI_INTERNALS__' in window)) {
    afterBoot = (await import('./demo/demo')).installDemo();
  }
  await boot();
  afterBoot?.();
}

void start();
