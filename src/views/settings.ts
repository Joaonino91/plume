// Réglages. Chaque changement est enregistré tout de suite par le cœur Rust (fichier JSON, sans la clé).
import {
  api,
  currentProvider,
  errorMessage,
  findProvider,
  modelsFor,
  providerName,
  ACCENTS,
  BACKDROPS,
  type Accent,
  type Backdrop,
  type Models,
  type ModelTier,
  type OpenTab,
  type ProviderInfo,
  type Theme,
} from '../lib/api';
import type { App } from '../lib/app';
import { h, icon, iconButton, ICONS, spacer } from '../lib/dom';
import { IS_ANDROID, IS_MAC, LANGUAGES, t } from '../lib/i18n';
import { openWhatsNew } from './whats-new';
import { permissionsCard } from './permissions';

/** Réglage propre à l'ordinateur (fenêtre, clavier, démarrage) : absent sur Android. */
function desktopOnly<T>(make: () => T): T | null {
  return IS_ANDROID ? null : make();
}

export function renderSettings(app: App): HTMLElement {
  const bar = h(
    'header',
    { class: 'bar', 'data-tauri-drag-region': true },
    iconButton(ICONS.back, t('common.back'), () => app.go('popup')),
    h('h1', { class: 'bar-title', 'data-tauri-drag-region': true }, t('settings.title')),
    spacer(),
    iconButton(ICONS.close, t('common.close'), () => void api.hideWindow()),
  );
  const body = h(
    'div',
    { class: 'scroll', 'data-scroll': true },
    keySection(app),
    // Sur Mac seulement : où en sont les autorisations (elles peuvent se perdre à une nouvelle version).
    permissionsCard(),
    modelSection(app),
    rulesSection(app),
    optionsSection(app),
    shortcutsSection(app),
    appearanceSection(app),
    updateSection(app),
    h('p', { class: 'about' }, t('settings.about', { version: app.snap.version })),
  );
  return h('div', { class: 'view settings' }, bar, body);
}

function section(title: string, ...children: (HTMLElement | null)[]): HTMLElement {
  return h('section', { class: 'card' }, h('h2', null, title), ...children);
}

function checkbox(label: string, checked: boolean, onChange: (checked: boolean, input: HTMLInputElement) => void): HTMLElement {
  const input = h('input', { type: 'checkbox', checked });
  input.addEventListener('change', () => onChange(input.checked, input));
  return h('label', { class: 'check' }, input, h('span', null, label));
}

/** Groupe de pastilles dont une seule est choisie. */
function choice<T extends string>(label: string, options: [T, HTMLElement | string][], current: T, onPick: (value: T) => void): HTMLElement {
  const buttons = options.map(([value, content]) => {
    const button = h(
      'button',
      {
        type: 'button',
        class: 'chip',
        role: 'radio',
        'aria-checked': String(value === current),
        onclick: () => {
          for (const other of buttons) other.setAttribute('aria-checked', String(other === button));
          onPick(value);
        },
      },
      content,
    );
    return button;
  });
  return h('div', { class: 'seg', role: 'radiogroup', 'aria-label': label }, ...buttons);
}

function message(): [HTMLParagraphElement, (text: string, kind?: 'ok' | 'error') => void] {
  const el = h('p', { class: 'msg', role: 'status', 'aria-live': 'polite' });
  return [
    el,
    (text, kind) => {
      el.textContent = text;
      el.dataset.kind = kind ?? '';
    },
  ];
}

// IA et clé API : le choix de l'IA, puis sa clé affichée masquée (4 derniers caractères),
// avec Changer, Tester et Supprimer.
function keySection(app: App): HTMLElement {
  const [msg, setMsg] = message();
  const current = currentProvider(app.snap);
  /** IA dont on saisit la clé : l'IA utilisée, ou celle choisie dans le menu. */
  let target: ProviderInfo = current;

  const select = h(
    'select',
    { id: 'provider', class: 'select select-wide' },
    ...app.snap.providers.map((p) => h('option', { value: p.id }, providerName(p))),
  );
  select.value = current.id;

  const masked = h('span', { class: 'key-mask' }, `•••• •••• ${app.snap.key.last4 ?? ''}`);

  const input = h('input', {
    type: 'password',
    id: 'new-key',
    class: 'field field-grow',
    autocomplete: 'off',
    spellcheck: 'false',
  });
  const editorLabel = h('label', { class: 'label', for: 'new-key' });
  const openPageLabel = h('span');
  const openPage = h(
    'button',
    { type: 'button', class: 'btn btn-small btn-inline', onclick: () => void api.openKeyPage(target.id) },
    openPageLabel,
    icon(ICONS.external),
  );
  const saveNew = h('button', { type: 'button', class: 'btn btn-primary' }, t('settings.key.saveNew'));
  const editor = h(
    'div',
    { class: 'stack', hidden: true },
    editorLabel,
    h(
      'div',
      { class: 'row' },
      input,
      saveNew,
      h('button', { type: 'button', class: 'btn', onclick: () => closeEditor() }, t('common.cancel')),
    ),
    openPage,
  );

  const confirm = h(
    'div',
    { class: 'stack', hidden: true },
    h('p', { class: 'body-text' }, t('settings.key.deleteConfirm')),
    h(
      'div',
      { class: 'row' },
      h('button', { type: 'button', class: 'btn btn-danger', onclick: () => void remove() }, t('settings.key.deleteYes')),
      h('button', { type: 'button', class: 'btn', onclick: () => (confirm.hidden = true) }, t('common.cancel')),
    ),
  );

  /** Ouvre le champ de saisie de clé pour une IA. `switching` : on change d'IA et elle n'a pas encore de clé. */
  function openEditor(provider: ProviderInfo, switching: boolean) {
    target = provider;
    editorLabel.textContent = switching ? t('settings.key.needKey', { vendor: provider.vendor }) : t('settings.key.newLabel');
    openPageLabel.textContent = t('onboarding.key.create', { vendor: provider.vendor });
    input.placeholder = provider.keyPlaceholder;
    input.value = '';
    confirm.hidden = true;
    editor.hidden = false;
    input.focus();
  }

  function closeEditor() {
    editor.hidden = true;
    input.value = '';
    target = current;
    select.value = current.id;
  }

  select.addEventListener('change', () => {
    const next = findProvider(app.snap, select.value);
    setMsg('');
    if (next.id === current.id) {
      closeEditor();
    } else if (app.snap.savedKeys[next.id]) {
      // Clé déjà enregistrée pour cette IA : on bascule tout de suite.
      api
        .setProvider(next.id)
        .then((snap) => {
          app.setSnapshot(snap);
          app.rerender();
        })
        .catch((error) => {
          select.value = current.id;
          setMsg(errorMessage(error, next.vendor), 'error');
        });
    } else {
      openEditor(next, true);
    }
  });

  async function saveKey() {
    saveNew.disabled = true;
    setMsg(t('settings.key.testing'));
    try {
      const snap = await api.saveApiKey(target.id, input.value);
      app.setSnapshot(snap);
      if (target.id !== current.id) {
        // Nouvelle IA : les modèles affichés changent, on redessine les réglages.
        app.rerender();
        return;
      }
      masked.textContent = `•••• •••• ${snap.key.last4 ?? ''}`;
      closeEditor();
      setMsg(t('settings.key.ok'), 'ok');
    } catch (error) {
      setMsg(errorMessage(error, target.vendor, true), 'error');
    } finally {
      saveNew.disabled = false;
    }
  }
  saveNew.addEventListener('click', () => void saveKey());
  input.addEventListener('keydown', (event) => {
    if (event.key === 'Enter') {
      event.preventDefault();
      void saveKey();
    }
  });

  async function test() {
    setMsg(t('settings.key.testing'));
    try {
      await api.testApiKey();
      setMsg(t('settings.key.ok'), 'ok');
    } catch (error) {
      setMsg(errorMessage(error, current.vendor), 'error');
    }
  }

  async function remove() {
    try {
      app.setSnapshot(await api.deleteApiKey());
      app.go('onboarding');
    } catch (error) {
      setMsg(errorMessage(error, current.vendor), 'error');
    }
  }

  return section(
    t('settings.key.title'),
    h('label', { class: 'label', for: 'provider' }, t('settings.key.provider')),
    select,
    h(
      'div',
      { class: 'row' },
      h('span', { class: 'label' }, t('settings.key.saved')),
      masked,
      spacer(),
      h(
        'button',
        {
          type: 'button',
          class: 'btn btn-small',
          onclick: () => (editor.hidden === false && target.id === current.id ? closeEditor() : openEditor(current, false)),
        },
        t('settings.key.change'),
      ),
      h('button', { type: 'button', class: 'btn btn-small', onclick: () => void test() }, t('settings.key.test')),
      h(
        'button',
        {
          type: 'button',
          class: 'btn btn-small',
          onclick: () => {
            closeEditor();
            confirm.hidden = false;
          },
        },
        t('settings.key.delete'),
      ),
    ),
    editor,
    confirm,
    msg,
  );
}

// Modèle : Rapide, Équilibré, Max, avec les identifiants de l'IA choisie modifiables en avancé.
function modelSection(app: App): HTMLElement {
  const provider = currentProvider(app.snap);
  const tiers: [ModelTier, string][] = [
    ['fast', t('settings.model.fast')],
    ['balanced', t('settings.model.balanced')],
    ['max', t('settings.model.max')],
  ];
  const saveModels = (models: Models) =>
    app.update({ providerModels: { ...app.snap.settings.providerModels, [provider.id]: models } });
  const fields = tiers.map(([tier, label]) => {
    const input = h('input', {
      type: 'text',
      id: `model-${tier}`,
      class: 'field',
      spellcheck: 'false',
      value: modelsFor(app.snap, provider)[tier],
    });
    input.addEventListener('change', () => {
      void saveModels({ ...modelsFor(app.snap, provider), [tier]: input.value }).then(
        () => (input.value = modelsFor(app.snap, provider)[tier]),
      );
    });
    return [h('label', { class: 'label', for: `model-${tier}` }, label), input] as const;
  });
  const reset = h(
    'button',
    {
      type: 'button',
      class: 'link-btn',
      onclick: () => {
        fields.forEach(([, input], i) => (input.value = provider.defaultModels[tiers[i][0]]));
        void saveModels({ ...provider.defaultModels });
      },
    },
    t('settings.model.reset'),
  );
  return section(
    t('settings.model.title'),
    choice(t('settings.model.title'), tiers, app.snap.settings.modelTier, (modelTier) => void app.update({ modelTier })),
    h('p', { class: 'hint' }, t('settings.model.hint')),
    h(
      'details',
      null,
      h('summary', null, t('settings.model.advanced', { ai: provider.label })),
      h('div', { class: 'model-ids' }, ...fields.flat()),
      reset,
    ),
  );
}

// Règles d'écriture perso. Tant qu'elles ne sont pas modifiées, elles suivent la langue de l'interface.
function rulesSection(app: App): HTMLElement {
  const defaultRules = t('settings.rules.default');
  const textarea = h('textarea', {
    class: 'field',
    rows: 4,
    'aria-label': t('settings.rules.title'),
    value: app.snap.settings.rules ?? defaultRules,
  });
  let timer: number | undefined;
  textarea.addEventListener('input', () => {
    window.clearTimeout(timer);
    timer = window.setTimeout(() => {
      const value = textarea.value;
      void app.update({ rules: value === defaultRules ? null : value });
    }, 500);
  });
  const reset = h(
    'button',
    {
      type: 'button',
      class: 'link-btn',
      onclick: () => {
        window.clearTimeout(timer);
        textarea.value = defaultRules;
        void app.update({ rules: null });
      },
    },
    t('settings.rules.reset'),
  );
  return section(t('settings.rules.title'), h('p', { class: 'hint' }, t('settings.rules.hint')), textarea, reset);
}

function optionsSection(app: App): HTMLElement {
  const s = app.snap.settings;
  const limit = h('input', {
    type: 'number',
    class: 'field field-number',
    min: 100,
    max: 100000,
    step: 500,
    value: String(s.autoRunLimit),
    'aria-label': t('settings.options.autoRunLimit'),
  });
  limit.addEventListener('change', () => {
    const value = Number(limit.value);
    if (Number.isFinite(value)) void app.update({ autoRunLimit: Math.round(value) }).then(() => (limit.value = String(app.snap.settings.autoRunLimit)));
  });
  const [msg, setMsg] = message();

  return section(
    t('settings.options.title'),
    checkbox(t('settings.options.autoRun'), s.autoRun, (autoRun) => void app.update({ autoRun })),
    h(
      'div',
      { class: 'sub' },
      h('span', null, t('settings.options.autoRunLimit')),
      limit,
      h('span', null, t('settings.options.characters')),
    ),
    desktopOnly(() => checkbox(t('settings.options.hideOnBlur'), s.hideOnBlur, (hideOnBlur) => void app.update({ hideOnBlur }))),
    checkbox(t('settings.options.stripEmDashes'), s.stripEmDashes, (stripEmDashes) => void app.update({ stripEmDashes })),
    desktopOnly(() => checkbox(t('settings.options.restoreClipboard'), s.restoreClipboard, (restoreClipboard) => void app.update({ restoreClipboard }))),
    desktopOnly(() => checkbox(t('settings.options.autostart'), app.snap.autostart, (enabled, input) => {
      api
        .setAutostart(enabled)
        .then((autostart) => {
          input.checked = autostart;
          app.setSnapshot({ ...app.snap, autostart });
        })
        .catch((error) => {
          input.checked = !enabled;
          setMsg(errorMessage(error, currentProvider(app.snap).vendor), 'error');
        });
    })),
    msg,
  );
}

const SHORTCUT_KEY_NAMES: Record<string, string> = { Ctrl: 'key.ctrl', Shift: 'key.shift', Alt: 'key.alt', Super: 'key.win' };

/** « Alt+Shift+T » affiché avec les noms de touches de la langue (« Alt + Umschalt + T » en allemand). */
function formatShortcut(shortcut: string): string {
  return shortcut
    .split('+')
    .map((part) => (SHORTCUT_KEY_NAMES[part] ? t(SHORTCUT_KEY_NAMES[part]) : part))
    .join(' + ');
}

/** Lit une combinaison au clavier. Il faut au moins Ctrl, Alt ou Win, plus une lettre, un chiffre ou une touche F. */
function readShortcut(event: KeyboardEvent): string | null {
  let key: string | null = null;
  if (/^Key[A-Z]$/.test(event.code)) key = event.code.slice(3);
  else if (/^Digit[0-9]$/.test(event.code)) key = event.code.slice(5);
  else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(event.code)) key = event.code;
  if (!key || !(event.ctrlKey || event.altKey || event.metaKey)) return null;
  const parts: string[] = [];
  if (event.ctrlKey) parts.push('Ctrl');
  if (event.altKey) parts.push('Alt');
  if (event.shiftKey) parts.push('Shift');
  if (event.metaKey) parts.push('Super');
  parts.push(key);
  return parts.join('+');
}

function shortcutsSection(app: App): HTMLElement {
  const s = app.snap.settings;
  const delayValue = h('span', { class: 'value' }, t('settings.shortcuts.ms', { n: s.doubleCopyDelayMs }));
  const delay = h('input', {
    type: 'range',
    id: 'double-delay',
    class: 'range',
    min: 300,
    max: 800,
    step: 50,
    value: String(s.doubleCopyDelayMs),
  });
  delay.addEventListener('input', () => (delayValue.textContent = t('settings.shortcuts.ms', { n: Number(delay.value) })));
  delay.addEventListener('change', () => void app.update({ doubleCopyDelayMs: Number(delay.value) }));

  const shortcut = h('input', {
    type: 'text',
    id: 'fallback-shortcut',
    // Pas de `field-grow` ici : dans une carte en colonne, il étirait le champ en hauteur.
    class: 'field',
    readonly: true,
    value: formatShortcut(s.fallbackShortcut),
  });
  shortcut.addEventListener('focus', () => (shortcut.value = t('settings.shortcuts.recording')));
  shortcut.addEventListener('blur', () => (shortcut.value = formatShortcut(app.snap.settings.fallbackShortcut)));
  shortcut.addEventListener('keydown', (event) => {
    if (event.key === 'Tab') return;
    event.preventDefault();
    if (event.key === 'Escape') {
      shortcut.blur();
      return;
    }
    const combo = readShortcut(event);
    if (!combo) return;
    void app.update({ fallbackShortcut: combo }).then(() => shortcut.blur());
  });

  const openTabs: [OpenTab, string][] = [
    ['translate', t('settings.shortcuts.openTranslate')],
    ['rewrite', t('settings.shortcuts.openRewrite')],
    ['last', t('settings.shortcuts.openLast')],
  ];
  const openLabel = t('settings.shortcuts.open', { shortcut: t('shortcut.trigger') });

  return section(
    t('settings.shortcuts.title'),
    h('span', { class: 'label' }, openLabel),
    choice(openLabel, openTabs, s.openTab, (openTab) => void app.update({ openTab })),
    // Android : ni double Ctrl + C ni raccourci de secours, Plume s'ouvre depuis le menu de sélection.
    ...(IS_ANDROID
      ? []
      : [
          h('label', { class: 'label', for: 'double-delay' }, t('settings.shortcuts.delay', { shortcut: t('shortcut.trigger') })),
          h('div', { class: 'row' }, delay, delayValue),
          h('label', { class: 'label', for: 'fallback-shortcut' }, t('settings.shortcuts.fallback')),
          shortcut,
          h('p', { class: 'hint' }, t('settings.shortcuts.fallbackHint')),
        ]),
  );
}

// Mises à jour : Plume regarde une fois par jour si une nouvelle version est publiée (activé par défaut).
// Il n'installe rien tout seul : « Télécharger » ouvre la page de la nouvelle version (sur Android,
// télécharge l'APK).
function updateSection(app: App): HTMLElement {
  const [msg, setMsg] = message();
  const download = h('button', { type: 'button', class: 'btn btn-small', hidden: true, onclick: () => void api.openUpdatePage() }, icon(ICONS.external), t('settings.update.download'));
  const show = (version: string | null) => {
    download.hidden = !version;
    setMsg(version ? t('settings.update.available', { version }) : t('settings.update.upToDate'), 'ok');
  };
  const checkNow = h('button', { type: 'button', class: 'btn btn-small' }, t('settings.update.checkNow'));
  checkNow.addEventListener('click', () => {
    checkNow.disabled = true;
    download.hidden = true;
    setMsg(t('settings.update.checking'));
    api
      .checkUpdates()
      .then(show)
      .catch((error: unknown) => setMsg(error === 'offline' ? t('error.offline') : t('settings.update.failed'), 'error'))
      .finally(() => (checkNow.disabled = false));
  });
  if (app.snap.update) show(app.snap.update);

  // « Quoi de neuf » avec toutes les versions dépliées, par-dessus les réglages.
  const whatsNew = h('button', { type: 'button', class: 'link-btn' }, t('settings.whatsNew'));
  whatsNew.addEventListener('click', () => {
    const view = whatsNew.closest<HTMLElement>('.view');
    if (!view) return;
    const { version } = app.snap;
    openWhatsNew(view, version, true, () => {
      if (app.snap.settings.lastSeenVersion !== version) void app.update({ lastSeenVersion: version });
      whatsNew.focus();
    });
  });

  // Sur Mac, pas de recherche de mises à jour pour l'instant (update.rs) : seulement « Quoi de neuf ».
  if (IS_MAC) return section(t('settings.update.title'), whatsNew);
  return section(
    t('settings.update.title'),
    checkbox(t('settings.update.auto'), app.snap.settings.checkUpdates, (checkUpdates) => void app.update({ checkUpdates })),
    h('div', { class: 'row' }, checkNow, download),
    msg,
    // Android : les nouveautés des versions passées parlent de Windows (« ton ordi », Ctrl + C + C).
    desktopOnly(() => whatsNew),
  );
}

function appearanceSection(app: App): HTMLElement {
  const s = app.snap.settings;
  const themes: [Theme, string][] = [
    ['system', t('settings.appearance.themeSystem')],
    ['light', t('settings.appearance.themeLight')],
    ['dark', t('settings.appearance.themeDark')],
  ];
  const accents: [Accent, HTMLElement][] = ACCENTS.map((accent) => [
    accent,
    h('span', { class: 'chip-content' }, h('i', { class: `swatch swatch-${accent}`, 'aria-hidden': 'true' }), t(`settings.appearance.accents.${accent}`)),
  ]);

  const backdrops: [Backdrop, HTMLElement][] = BACKDROPS.map((backdrop) => [
    backdrop,
    h('span', { class: 'chip-content' }, h('i', { class: `swatch backdrop-swatch backdrop-${backdrop}`, 'aria-hidden': 'true' }), t(`settings.appearance.backdrops.${backdrop}`)),
  ]);

  // Le style de la fenêtre ne change qu'au démarrage : un bouton redémarre Plume quand il faut.
  const restart = h(
    'div',
    { class: 'restart' },
    h('p', { class: 'hint' }, t('settings.appearance.windowRestart')),
    h('button', { type: 'button', class: 'btn btn-small', onclick: () => void api.restartApp() }, t('settings.appearance.restart')),
  );
  const syncRestart = () => (restart.hidden = app.snap.settings.windowStyle === app.snap.windowStyleActive);
  syncRestart();
  const language = h(
    'select',
    { class: 'select', id: 'ui-language' },
    h('option', { value: 'auto' }, t('settings.appearance.languageAuto')),
    ...LANGUAGES.map(({ code, name }) => h('option', { value: code, lang: code }, name)),
  );
  language.value = s.uiLanguage;
  language.addEventListener('change', () => void app.update({ uiLanguage: language.value }));

  return section(
    t('settings.appearance.title'),
    h('span', { class: 'label' }, t('settings.appearance.theme')),
    choice(t('settings.appearance.theme'), themes, s.theme, (theme) => void app.update({ theme })),
    h('span', { class: 'label' }, t('settings.appearance.accent')),
    choice(t('settings.appearance.accent'), accents, s.accent, (accent) => void app.update({ accent })),
    h('span', { class: 'label' }, t('settings.appearance.backdrop')),
    choice(t('settings.appearance.backdrop'), backdrops, s.backdrop, (backdrop) => void app.update({ backdrop })),
    desktopOnly(() => h('span', { class: 'label' }, t('settings.appearance.window'))),
    desktopOnly(() =>
      choice(
        t('settings.appearance.window'),
        [
          ['native', t('settings.appearance.windowNative')],
          ['rounded', t('settings.appearance.windowRounded')],
        ],
        s.windowStyle,
        (windowStyle) => {
          void app.update({ windowStyle });
          syncRestart();
        },
      ),
    ),
    desktopOnly(() => restart),
    h('label', { class: 'label', for: 'ui-language' }, t('settings.appearance.language')),
    language,
  );
}
