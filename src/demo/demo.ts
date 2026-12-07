/**
 * Mode démo : l'interface de Plume dans un navigateur, sans le cœur Rust, avec des textes d'exemple.
 * Sert aux captures d'écran du README et à vérifier chaque écran dans chaque langue et chaque thème.
 *
 * Seulement en développement (`npm run dev`, puis http://localhost:1420/) : `main.ts` ne charge ce
 * fichier que si `import.meta.env.DEV` est vrai, donc il n'existe pas dans l'app publiée.
 * Aucune clé, aucun appel réseau : les réponses « de l'IA » sont écrites ici.
 *
 * Réglages dans l'adresse, par exemple `?lang=de&theme=dark&tab=rewrite` :
 * - `view` : popup (par défaut), settings ou onboarding
 * - `lang` : fr (par défaut), en, es, de, it
 * - `theme` : light (par défaut), dark ou system
 * - `accent`, `backdrop` : une valeur de `ACCENTS` ou `BACKDROPS`
 * - `window` : rounded (par défaut, coins arrondis et ombre dessinés) ou native
 * - `tab` : translate (par défaut) ou rewrite
 * - `stream=0` : affiche le résultat d'un coup, sans l'effet d'écriture
 * - `bg=0` : pas de fond « bureau » autour de la fenêtre
 * - `shared` : translate, fix ou share, comme un texte reçu d'une autre app sur Android (la carte).
 *   À ouvrir avec l'apparence d'un téléphone Android (outils du navigateur), sinon rien ne change.
 */
import { emit } from '@tauri-apps/api/event';
import { mockIPC } from '@tauri-apps/api/mocks';

import {
  ACCENTS,
  BACKDROPS,
  type Accent,
  type AiRequest,
  type AppSnapshot,
  type Backdrop,
  type ProviderInfo,
  type Settings,
  type Tab,
  type Theme,
  type View,
} from '../lib/api';

const LANGS = ['fr', 'en', 'es', 'de', 'it'] as const;
type Lang = (typeof LANGS)[number];

/** Même liste que src-tauri/src/providers.rs. */
const PROVIDERS: ProviderInfo[] = [
  { id: 'anthropic', label: 'Claude', vendor: 'Anthropic', keyPlaceholder: 'sk-ant-…', defaultModels: { fast: 'claude-haiku-5-5', balanced: 'claude-sonnet-5-5', max: 'claude-opus-5-5' } },
  { id: 'openai', label: 'ChatGPT', vendor: 'OpenAI', keyPlaceholder: 'sk-…', defaultModels: { fast: 'gpt-6-luna', balanced: 'gpt-6.2-sol', max: 'gpt-6.2-astra' } },
  { id: 'gemini', label: 'Gemini', vendor: 'Google', keyPlaceholder: 'AIza…', defaultModels: { fast: 'gemini-3.5-flash-lite', balanced: 'gemini-3.6-flash', max: 'gemini-4-carbon' } },
  { id: 'mistral', label: 'Mistral', vendor: 'Mistral AI', keyPlaceholder: '', defaultModels: { fast: 'mistral-small-latest', balanced: 'mistral-medium-latest', max: 'mistral-large-latest' } },
  { id: 'xai', label: 'Grok', vendor: 'xAI', keyPlaceholder: 'xai-…', defaultModels: { fast: 'grok-4.20-0309-non-reasoning', balanced: 'grok-4.3', max: 'grok-4.7' } },
  { id: 'deepseek', label: 'DeepSeek', vendor: 'DeepSeek', keyPlaceholder: 'sk-…', defaultModels: { fast: 'deepseek-flash', balanced: 'deepseek-flash', max: 'deepseek-v4-pro' } },
];

/** Exemples : le texte copié et la réponse attendue, pour chaque langue de l'interface. */
const SAMPLES: Record<Lang, Record<Tab, { text: string; result: string }>> = {
  fr: {
    translate: {
      text: "Salut Marie ! J'ai regardé ton devis hier soir, tout me va. Tu peux m'envoyer la facture quand tu veux. Bonne journée !",
      result: "Hi Marie! I looked at your quote last night and it all works for me. Feel free to send me the invoice whenever you're ready. Have a great day!",
    },
    rewrite: {
      text: "salut marie, jai regarder ton devis hier soir et je pense quon peux le valider. tu peux menvoyer la facture stp",
      result: "Salut Marie, j'ai regardé ton devis hier soir et je pense qu'on peut le valider. Tu peux m'envoyer la facture, stp ?",
    },
  },
  en: {
    translate: {
      text: "Hi Marie! I looked at your quote last night and it all works for me. Feel free to send me the invoice whenever you're ready. Have a great day!",
      result: "Salut Marie ! J'ai regardé ton devis hier soir, tout me va. Tu peux m'envoyer la facture quand tu veux. Bonne journée !",
    },
    rewrite: {
      text: "hi marie, i looked at you're quote last night and i think we can aprove it. can you send me the invoice",
      result: "Hi Marie, I looked at your quote last night and I think we can approve it. Can you send me the invoice?",
    },
  },
  es: {
    translate: {
      text: '¡Hola, Marie! Anoche miré tu presupuesto y me parece todo bien. Mándame la factura cuando quieras. ¡Que tengas un buen día!',
      result: "Salut Marie ! J'ai regardé ton devis hier soir, tout me va. Tu peux m'envoyer la facture quand tu veux. Bonne journée !",
    },
    rewrite: {
      text: 'hola marie, mire tu presupuesto anoche y creo que podemos aprobarlo. me puedes mandar la factura',
      result: 'Hola, Marie: miré tu presupuesto anoche y creo que podemos aprobarlo. ¿Me puedes mandar la factura?',
    },
  },
  de: {
    translate: {
      text: 'Hallo Marie! Ich habe mir gestern Abend dein Angebot angesehen, passt alles. Schick mir die Rechnung, wann du willst. Schönen Tag noch!',
      result: "Salut Marie ! J'ai regardé ton devis hier soir, tout me va. Tu peux m'envoyer la facture quand tu veux. Bonne journée !",
    },
    rewrite: {
      text: 'hallo marie, ich habe dein angebot gestern abend angeschaut und ich denke wir können es freigeben. kannst du mir die rechnung schicken',
      result: 'Hallo Marie, ich habe dein Angebot gestern Abend angeschaut und ich denke, wir können es freigeben. Kannst du mir die Rechnung schicken?',
    },
  },
  it: {
    translate: {
      text: 'Ciao Marie! Ieri sera ho guardato il tuo preventivo e mi va tutto bene. Mandami pure la fattura quando vuoi. Buona giornata!',
      result: "Salut Marie ! J'ai regardé ton devis hier soir, tout me va. Tu peux m'envoyer la facture quand tu veux. Bonne journée !",
    },
    rewrite: {
      text: 'ciao marie, ho guardato il tuo preventivo ieri sera e penso che possiamo aprovarlo. mi puoi mandare la fattura',
      result: 'Ciao Marie, ho guardato il tuo preventivo ieri sera e penso che possiamo approvarlo. Mi puoi mandare la fattura?',
    },
  },
};

function pick<T extends string>(value: string | null, allowed: readonly T[], fallback: T): T {
  return value !== null && (allowed as readonly string[]).includes(value) ? (value as T) : fallback;
}

/** Installe le faux cœur Rust. Renvoie ce qu'il faut faire une fois l'interface prête. */
export function installDemo(): () => void {
  const params = new URLSearchParams(window.location.search);
  const lang = pick(params.get('lang'), LANGS, 'fr');
  const view = pick<View>(params.get('view'), ['popup', 'settings', 'onboarding'], 'popup');
  const tab = pick<Tab>(params.get('tab'), ['translate', 'rewrite'], 'translate');
  const theme = pick<Theme>(params.get('theme'), ['light', 'dark', 'system'], 'light');
  const windowStyle = pick(params.get('window'), ['native', 'rounded'] as const, 'rounded');
  const stream = params.get('stream') !== '0';
  const withKey = view !== 'onboarding';
  const shared = params.has('shared') ? pick(params.get('shared'), ['translate', 'fix', 'share'] as const, 'translate') : null;

  let settings: Settings = {
    settingsVersion: 2,
    uiLanguage: lang,
    theme,
    accent: pick<Accent>(params.get('accent'), ACCENTS, 'yellow'),
    backdrop: pick<Backdrop>(params.get('backdrop'), BACKDROPS, 'plain'),
    windowStyle,
    provider: 'anthropic',
    modelTier: 'balanced',
    providerModels: {},
    rules: null,
    autoRun: true,
    autoRunLimit: 5000,
    hideOnBlur: false,
    stripEmDashes: true,
    restoreClipboard: false,
    doubleCopyDelayMs: 500,
    fallbackShortcut: 'Alt+Shift+T',
    openTab: tab,
    lastTab: tab,
    translateTarget: 'auto',
    rewriteMode: 'fix',
    showChanges: true,
    onboardingDone: withKey,
    checkUpdates: true,
    updateDismissed: '',
    /** `?whatsnew=1` : fait comme si Plume venait d'être mis à jour (« Quoi de neuf » s'affiche). */
    lastSeenVersion: params.get('whatsnew') === '1' ? '1.2.0' : '1.2.5',
  };
  let autostart = true;
  /** `?update=1.3.0` : fait comme si cette version était publiée sur GitHub. */
  const update = params.get('update');
  const savedKeys: Record<string, string> = withKey ? { anthropic: 'Qd7x' } : {};

  const snapshot = (): AppSnapshot => {
    const uiLang = settings.uiLanguage === 'auto' ? lang : settings.uiLanguage;
    const last4 = savedKeys[settings.provider] ?? null;
    return {
      settings,
      uiLang,
      key: { saved: last4 !== null, last4 },
      savedKeys: { ...savedKeys },
      providers: PROVIDERS,
      windowStyleActive: windowStyle,
      autostart,
      paused: false,
      view,
      version: '1.2.5',
      update: settings.checkUpdates ? update : null,
    };
  };

  /** Réponse écrite à l'avance pour les exemples ; sinon Plume renvoie le texte tel quel. */
  const answer = (request: AiRequest): string => {
    for (const samples of Object.values(SAMPLES)) {
      const sample = samples[request.tab];
      if (sample.text === request.text) return sample.result;
    }
    return request.text;
  };

  const respond = (request: AiRequest): void => {
    const full = answer(request);
    // En Auto, la langue choisie par Plume : l'anglais pour l'exemple français, le français sinon.
    const autoTarget = request.tab === 'translate' && request.target === 'auto' ? (full === SAMPLES.fr.translate.result ? 'en' : 'fr') : null;
    const send = (kind: 'chunk' | 'done', text: string) => void emit('plume://ai', { id: request.id, kind, text, error: null, autoTarget });
    if (!stream) {
      send('done', full);
      return;
    }
    const words = full.split(/(?<=\s)/);
    let i = 0;
    const timer = window.setInterval(() => {
      i += 1;
      const text = words.slice(0, i).join('');
      if (i >= words.length) {
        window.clearInterval(timer);
        send('done', text);
      } else {
        send('chunk', text);
      }
    }, 45);
  };

  mockIPC(
    (cmd, payload) => {
      const args = (payload ?? {}) as Record<string, unknown>;
      switch (cmd) {
        case 'get_app_state':
          return snapshot();
        case 'save_settings':
          settings = args.settings as Settings;
          return snapshot();
        case 'set_provider':
          settings = { ...settings, provider: args.providerId as string };
          return snapshot();
        case 'save_api_key': {
          const key = String(args.key ?? '');
          savedKeys[args.providerId as string] = key.slice(-4);
          return snapshot();
        }
        case 'delete_api_key':
          delete savedKeys[settings.provider];
          return snapshot();
        case 'finish_onboarding':
          settings = { ...settings, onboardingDone: true };
          return snapshot();
        case 'set_autostart':
          autostart = Boolean(args.enabled);
          return autostart;
        case 'run_ai':
          respond(args.request as AiRequest);
          return null;
        case 'check_updates':
          return update;
        case 'take_shared_text':
          if (!shared) return null;
          return { text: SAMPLES[lang][shared === 'fix' ? 'rewrite' : tab].text, canReplace: shared !== 'share', action: shared };
        default:
          // test_api_key, open_key_page, hide_window, copy_result, replace_result, restart_app, set_view, cancel_ai,
          // open_update_page, share_result, paint_screen
          return null;
      }
    },
    { shouldMockEvents: true },
  );

  // Android : une app neutre derrière la carte, à la place de l'app d'où vient le texte.
  if (shared) {
    document.documentElement.style.background = 'linear-gradient(180deg, #dfe7f1, #f3efe7)';
  } else if (windowStyle === 'rounded' && params.get('bg') !== '0') {
    // Un fond de bureau neutre autour de la fenêtre aux coins arrondis, pour les captures.
    const dark = theme === 'dark' || (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);
    document.documentElement.style.background = dark
      ? 'linear-gradient(135deg, #2b2d33, #1b1c20)'
      : 'linear-gradient(135deg, #dfe5ee, #efe9df)';
  }

  // Comme un Ctrl + C + C : le texte d'exemple arrive dans la popup, et Plume se lance.
  return () => {
    if (view === 'popup' && !shared) void emit('plume://capture', { text: SAMPLES[lang][tab].text });
  };
}
