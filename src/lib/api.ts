// Appels aux commandes du cœur Rust. L'interface ne reçoit jamais de clé API :
// seulement « une clé est enregistrée » et ses 4 derniers caractères.
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import { t } from './i18n';

export type View = 'onboarding' | 'popup' | 'settings';
export type Theme = 'system' | 'light' | 'dark';
/** Couleurs d'accent (même liste que dans settings.rs). Le jaune, couleur de Plume, reste le premier et celui par défaut. */
export const ACCENTS = ['yellow', 'green', 'teal', 'blue', 'purple', 'pink'] as const;
export type Accent = (typeof ACCENTS)[number];
export type ModelTier = 'fast' | 'balanced' | 'max';
export type Tab = 'translate' | 'rewrite';
/** Onglet ouvert par Ctrl + C + C : toujours le même, ou le dernier utilisé. */
export type OpenTab = Tab | 'last';
/** Fonds de la fenêtre (même liste que dans settings.rs) : uni, puis des dégradés. */
export const BACKDROPS = ['plain', 'honey', 'dawn', 'lagoon', 'mint', 'lavender'] as const;
export type Backdrop = (typeof BACKDROPS)[number];

/** Langues cibles de la traduction (même liste que dans settings.rs). */
export const TRANSLATE_TARGETS = ['auto', 'fr', 'en', 'es', 'pt', 'it', 'de', 'nl', 'id', 'ms', 'zh', 'ja', 'ko', 'ar'] as const;
/** Modes de réécriture (même liste que dans settings.rs). */
export const REWRITE_MODES = ['fix', 'improve', 'pro', 'casual', 'shorter'] as const;

export interface Models {
  fast: string;
  balanced: string;
  max: string;
}

/** Une IA proposée dans le menu (la liste vient du Rust, providers.rs). */
export interface ProviderInfo {
  id: string;
  /** Nom de l'IA : Claude, ChatGPT, Gemini… */
  label: string;
  /** Entreprise chez qui on crée la clé : Anthropic, OpenAI, Google… */
  vendor: string;
  keyPlaceholder: string;
  defaultModels: Models;
}

export interface Settings {
  /** Version du fichier de réglages (renvoyée telle quelle au Rust). */
  settingsVersion: number;
  uiLanguage: string;
  theme: Theme;
  accent: Accent;
  backdrop: Backdrop;
  /** Appliqué au prochain démarrage. */
  windowStyle: 'native' | 'rounded';
  /** IA choisie. */
  provider: string;
  modelTier: ModelTier;
  /** Modèles modifiés à la main, par IA. */
  providerModels: Record<string, Models>;
  /** `null` : règles par défaut, qui suivent la langue de l'interface. */
  rules: string | null;
  autoRun: boolean;
  autoRunLimit: number;
  hideOnBlur: boolean;
  stripEmDashes: boolean;
  restoreClipboard: boolean;
  doubleCopyDelayMs: number;
  fallbackShortcut: string;
  openTab: OpenTab;
  lastTab: Tab;
  translateTarget: string;
  rewriteMode: string;
  showChanges: boolean;
  onboardingDone: boolean;
  /** Chercher une fois par jour si une nouvelle version de Plume est publiée sur GitHub. */
  checkUpdates: boolean;
  /** Nouvelle version dont le bandeau a été masqué dans la popup (vide : aucune). */
  updateDismissed: string;
  /** Dernière version dont « Quoi de neuf » a été vu (vide : jamais, ou réglages d'avant la 1.2.0). */
  lastSeenVersion: string;
}

export interface KeyStatus {
  saved: boolean;
  last4: string | null;
}

export interface AppSnapshot {
  settings: Settings;
  uiLang: string;
  /** La clé de l'IA choisie. */
  key: KeyStatus;
  /** IA → 4 derniers caractères, pour chaque clé enregistrée. */
  savedKeys: Record<string, string>;
  providers: ProviderInfo[];
  /** Style de la fenêtre actuelle (celui du démarrage). */
  windowStyleActive: 'native' | 'rounded';
  autostart: boolean;
  paused: boolean;
  view: View;
  version: string;
  /** Nouvelle version de Plume trouvée sur GitHub (« 1.2.0 »), sinon `null`. */
  update: string | null;
}

/** Une demande de traduction ou de réécriture. */
export interface AiRequest {
  /** Numéro de la demande : les réponses d'une demande plus ancienne sont ignorées. */
  id: number;
  tab: Tab;
  target: string;
  /** Un mode de `REWRITE_MODES`, ou « custom » avec `instruction`. */
  mode: string;
  instruction: string | null;
  text: string;
}

/** Réponse de l'IA au fil de l'eau. `text` est toujours le texte complet reçu jusque-là. */
export interface AiEvent {
  id: number;
  kind: 'chunk' | 'done' | 'error';
  text: string | null;
  error: unknown;
  /** Traduire en Auto : la langue choisie par Plume (un code de `TRANSLATE_TARGETS`). */
  autoTarget?: string | null;
}

export const api = {
  getAppState: () => invoke<AppSnapshot>('get_app_state'),
  saveSettings: (settings: Settings) => invoke<AppSnapshot>('save_settings', { settings }),
  saveApiKey: (providerId: string, key: string) => invoke<AppSnapshot>('save_api_key', { providerId, key }),
  setProvider: (providerId: string) => invoke<AppSnapshot>('set_provider', { providerId }),
  testApiKey: () => invoke<void>('test_api_key'),
  deleteApiKey: () => invoke<AppSnapshot>('delete_api_key'),
  setAutostart: (enabled: boolean) => invoke<boolean>('set_autostart', { enabled }),
  finishOnboarding: () => invoke<AppSnapshot>('finish_onboarding'),
  openKeyPage: (providerId: string) => invoke<void>('open_key_page', { providerId }),
  hideWindow: () => invoke<void>('hide_window'),
  /** Copier : met le résultat dans le presse-papiers. */
  copyResult: (text: string) => invoke<void>('copy_result', { text }),
  /**
   * Remplacer : Plume se cache et recolle le résultat dans l'app d'origine.
   * Erreur `elevated`, `noTarget` ou `accessibility` (Mac) : impossible de recoller, mais le résultat a été copié.
   */
  replaceResult: (text: string) => invoke<void>('replace_result', { text }),
  /** Redémarre Plume (pour appliquer le style de la fenêtre) ; il rouvre ensuite ses réglages. */
  restartApp: () => invoke<void>('restart_app'),
  /** Dit au Rust quelle vue est affichée (« masquer quand je clique ailleurs » ne vaut que pour la popup). */
  setView: (view: View) => invoke<void>('set_view', { view }),
  /** Lance une traduction ou une réécriture ; la réponse arrive par `onAi`. */
  runAi: (request: AiRequest) => invoke<void>('run_ai', { request }),
  cancelAi: () => invoke<void>('cancel_ai'),
  /** « Vérifier maintenant » : la nouvelle version de Plume, ou `null` s'il est à jour. */
  checkUpdates: () => invoke<string | null>('check_updates'),
  /** Ouvre dans le navigateur la page de la dernière version de Plume. */
  openUpdatePage: () => invoke<void>('open_update_page'),
  /**
   * Android : le texte reçu par cet écran de Plume (menu de sélection ou Partager), une seule fois.
   * `null` : écran ouvert par l'icône. `canReplace` : Remplacer peut renvoyer le résultat à l'app d'origine.
   */
  takeSharedText: () => invoke<SharedText | null>('take_shared_text'),
  /** Android : ouvre le menu Partager d'Android avec le résultat. */
  shareResult: (text: string) => invoke<void>('share_result', { text }),
  /** Android : couleur des bandes derrière les barres du téléphone (`#RRGGBB` ou `#AARRGGBB`, `null` : transparent). */
  paintScreen: (color: string | null) => invoke<void>('paint_screen', { color }),
};

/**
 * Android : texte reçu d'une autre app. `action` : l'entrée touchée dans le menu de sélection
 * (« Traduire avec Plume », « Corriger avec Plume »), ou `share` pour Partager.
 */
export interface SharedText {
  text: string;
  canReplace: boolean;
  action: 'translate' | 'fix' | 'share';
}

export function onAi(callback: (event: AiEvent) => void): Promise<UnlistenFn> {
  return listen<AiEvent>('plume://ai', (event) => callback(event.payload));
}

/** Ce que Ctrl + C + C ou le raccourci de secours a capturé. */
export interface Captured {
  /** Le texte copié, `null` si rien n'a été copié ou si le texte est privé. */
  text: string | null;
  /** L'app d'origine a marqué le texte « à ne pas garder » (un mot de passe) : Plume ne l'a pas lu. */
  private?: boolean;
}

export function onCapture(callback: (captured: Captured) => void): Promise<UnlistenFn> {
  return listen<Captured>('plume://capture', (event) => callback(event.payload));
}

/** Remplacer n'a pas pu revenir dans l'app d'origine : rien n'a été collé, le résultat est copié. */
export function onReplaceFailed(callback: () => void): Promise<UnlistenFn> {
  return listen('plume://replace-failed', () => callback());
}

/** L'IA choisie (ou la première de la liste si l'identifiant est inconnu). */
export function currentProvider(snap: AppSnapshot): ProviderInfo {
  return findProvider(snap, snap.settings.provider);
}

export function findProvider(snap: AppSnapshot, id: string): ProviderInfo {
  return snap.providers.find((p) => p.id === id) ?? snap.providers[0];
}

/** Nom affiché dans le menu : « ChatGPT (OpenAI) », ou juste « DeepSeek » quand c'est le même nom. */
export function providerName(provider: ProviderInfo): string {
  return provider.label === provider.vendor ? provider.label : `${provider.label} (${provider.vendor})`;
}

/** Modèles utilisés pour une IA : ceux modifiés à la main, sinon ceux par défaut. */
export function modelsFor(snap: AppSnapshot, provider: ProviderInfo): Models {
  return snap.settings.providerModels[provider.id] ?? provider.defaultModels;
}

/** Le cœur Rust demande d'afficher une vue (clic sur l'icône, menu de la zone de notification…). */
export function onView(callback: (view: View) => void): Promise<UnlistenFn> {
  return listen<View>('plume://view', (event) => callback(event.payload));
}

/** La détection a été mise en pause ou relancée depuis la zone de notification. */
export function onPaused(callback: (paused: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>('plume://paused', (event) => callback(event.payload));
}

/** Une nouvelle version de Plume a été trouvée (ou n'est plus à signaler : `null`). */
export function onUpdate(callback: (version: string | null) => void): Promise<UnlistenFn> {
  return listen<string | null>('plume://update', (event) => callback(event.payload));
}

const ERROR_CODES = [
  'emptyKey',
  'invalidKey',
  'noCredits',
  'rateLimited',
  'overloaded',
  'offline',
  'keychain',
  'settings',
  'modelNotFound',
  'tooLong',
  'refused',
  'elevated',
  'noTarget',
  'accessibility',
  'clipboard',
  'unknown',
] as const;
type ErrorCode = (typeof ERROR_CODES)[number];

function errorCode(error: unknown): ErrorCode {
  return typeof error === 'string' && (ERROR_CODES as readonly string[]).includes(error) ? (error as ErrorCode) : 'unknown';
}

/**
 * Message clair pour une erreur renvoyée par le Rust.
 * `vendor` : le fournisseur concerné (pour « Ton compte OpenAI n'a plus de crédits »).
 * `keyEntry` : la clé vient d'être saisie.
 */
export function errorMessage(error: unknown, vendor: string, keyEntry = false): string {
  const code = errorCode(error);
  if (code === 'invalidKey' && keyEntry) return t('error.invalidKeyOnboarding', { vendor });
  return t(`error.${code}`, { vendor });
}
