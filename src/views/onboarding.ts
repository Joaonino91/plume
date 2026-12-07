// Premier lancement : accueil, clé API, mini tuto. Sans clé valide, rien d'autre n'est accessible.
import logoUrl from '../assets/plume-icone.svg';
import { api, currentProvider, errorMessage, findProvider, providerName } from '../lib/api';
import type { App } from '../lib/app';
import { h, icon, iconButton, ICONS, spacer } from '../lib/dom';
import { IS_ANDROID, t } from '../lib/i18n';
import { permissionsCard } from './permissions';
import { hasTeaser, openTeaser } from './whats-new';

export function renderOnboarding(app: App): HTMLElement {
  const view = h('div', { class: 'view onboarding' });
  /** IA choisie dans le menu de l'étape 2. */
  let chosen = app.snap.settings.provider;

  const bar = () =>
    h(
      'header',
      { class: 'bar', 'data-tauri-drag-region': true },
      h(
        'div',
        { class: 'brand', 'data-tauri-drag-region': true },
        h('img', { src: logoUrl, alt: '', draggable: 'false', 'data-tauri-drag-region': true }),
        h('span', { class: 'brand-name', 'data-tauri-drag-region': true }, 'Plume'),
      ),
      spacer(),
      iconButton(ICONS.close, t('common.close'), () => void api.hideWindow()),
    );

  const footer = (step: number, ...buttons: HTMLElement[]) =>
    h('footer', { class: 'foot' }, h('span', { class: 'step-count' }, t('onboarding.step', { n: step })), spacer(), ...buttons);

  function show(step: 1 | 2 | 3) {
    const [body, foot] = step === 1 ? welcome() : step === 2 ? keyStep() : tutorial();
    view.replaceChildren(bar(), body, foot);
    view.querySelector<HTMLElement>('[data-autofocus]')?.focus();
  }

  // 1. Accueil
  function welcome(): [HTMLElement, HTMLElement] {
    const data = ['data1', 'data2', 'data3', 'data4'].map((key) =>
      h('li', null, icon(ICONS.check), h('span', null, t(`onboarding.welcome.${key}`))),
    );
    const body = h(
      'div',
      { class: 'scroll' },
      h(
        'div',
        { class: 'hero' },
        h('img', { src: logoUrl, alt: '', draggable: 'false' }),
        h('h1', { class: 'title' }, t('onboarding.welcome.title')),
        h('p', { class: 'tagline' }, t('app.tagline')),
      ),
      h('section', { class: 'card' }, h('h2', null, t('onboarding.welcome.dataTitle')), h('ul', { class: 'checks' }, ...data)),
    );
    const start = h('button', { type: 'button', class: 'btn btn-primary', 'data-autofocus': true, onclick: () => show(2) }, t('onboarding.welcome.start'));
    return [body, footer(1, start)];
  }

  // 2. L'IA et sa clé API : choisir l'IA, créer la clé chez le fournisseur (le bouton ouvre la bonne page), la coller.
  function keyStep(): [HTMLElement, HTMLElement] {
    const provider = findProvider(app.snap, chosen);
    const vendor = provider.vendor;

    const select = h(
      'select',
      { id: 'provider', class: 'select select-wide', 'data-autofocus': true },
      ...app.snap.providers.map((p) => h('option', { value: p.id }, providerName(p))),
    );
    select.value = provider.id;
    select.addEventListener('change', () => {
      chosen = select.value;
      show(2);
      view.querySelector<HTMLSelectElement>('#provider')?.focus();
    });

    const input = h('input', {
      type: 'password',
      id: 'api-key',
      class: 'field',
      autocomplete: 'off',
      spellcheck: 'false',
      placeholder: provider.keyPlaceholder,
    });
    const message = h('p', { class: 'msg', role: 'status', 'aria-live': 'polite' });
    const submit = h('button', { type: 'button', class: 'btn btn-primary' }, t('onboarding.key.submit'));

    async function save() {
      submit.disabled = true;
      message.dataset.kind = '';
      message.textContent = t('onboarding.key.testing');
      try {
        const snap = await api.saveApiKey(provider.id, input.value);
        input.value = '';
        app.setSnapshot(snap);
        show(3);
      } catch (error) {
        message.dataset.kind = 'error';
        message.textContent = errorMessage(error, vendor, true);
        submit.disabled = false;
        input.focus();
      }
    }
    submit.addEventListener('click', () => void save());
    input.addEventListener('keydown', (event) => {
      if (event.key === 'Enter') {
        event.preventDefault();
        void save();
      }
    });

    const body = h(
      'div',
      { class: 'scroll' },
      h('h1', { class: 'page-title' }, t('onboarding.key.title')),
      h('p', { class: 'body-text' }, t('onboarding.key.intro')),
      h('label', { class: 'label', for: 'provider' }, t('onboarding.key.providerLabel')),
      select,
      h(
        'section',
        { class: 'card' },
        h('p', { class: 'body-text' }, t('onboarding.key.howto', { vendor })),
        h(
          'button',
          { type: 'button', class: 'btn btn-inline', onclick: () => void api.openKeyPage(provider.id) },
          t('onboarding.key.create', { vendor }),
          icon(ICONS.external),
        ),
        h('p', { class: 'hint' }, t('onboarding.key.credits', { vendor })),
      ),
      h('label', { class: 'label', for: 'api-key' }, t('onboarding.key.label')),
      input,
      message,
    );
    const back = h('button', { type: 'button', class: 'btn', onclick: () => show(1) }, t('common.back'));
    return [body, footer(2, back, submit)];
  }

  // 3. Mini tuto
  function tutorial(): [HTMLElement, HTMLElement] {
    const autostart = h('input', { type: 'checkbox', checked: true });
    const done = h('button', { type: 'button', class: 'btn btn-primary', 'data-autofocus': true }, t('onboarding.tuto.done'));
    done.addEventListener('click', async () => {
      done.disabled = true;
      try {
        // Android : Plume ne se lance pas avec le téléphone, le menu de sélection l'ouvre.
        if (!IS_ANDROID) await api.setAutostart(autostart.checked);
      } catch {
        // Le démarrage avec Windows se règle aussi plus tard dans les réglages.
      }
      try {
        app.setSnapshot(await api.finishOnboarding());
        // La carte qui annonce la suite, si la version en a une : les nouveaux venus la voient aussi.
        if (hasTeaser(app.snap.version)) openTeaser(view, () => app.go('popup'));
        else app.go('popup');
      } catch (error) {
        done.disabled = false;
        message.dataset.kind = 'error';
        message.textContent = errorMessage(error, currentProvider(app.snap).vendor);
      }
    });
    const message = h('p', { class: 'msg', role: 'status' });
    const body = h(
      'div',
      { class: 'scroll' },
      h('h1', { class: 'page-title' }, t('onboarding.tuto.title')),
      // Sur Mac seulement : les deux autorisations sans lesquelles ⌘ + C + C et Remplacer ne marchent pas.
      permissionsCard(),
      h(
        'ol',
        { class: 'steps' },
        h('li', null, t('onboarding.tuto.step1')),
        h('li', null, h('strong', null, t('onboarding.tuto.step2'))),
        h('li', null, t('onboarding.tuto.step3')),
      ),
      IS_ANDROID ? null : h('p', { class: 'hint' }, t('onboarding.tuto.tray')),
      IS_ANDROID ? null : h('label', { class: 'check' }, autostart, h('span', null, t('onboarding.tuto.autostart'))),
      message,
    );
    return [body, footer(3, done)];
  }

  show(1);
  return view;
}
