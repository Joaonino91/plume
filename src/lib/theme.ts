import type { Accent, Backdrop, Theme } from './api';

const darkQuery = window.matchMedia('(prefers-color-scheme: dark)');
let lastTheme: Theme = 'system';
let lastAccent: Accent = 'yellow';
let lastBackdrop: Backdrop = 'plain';

/**
 * Applique le thème (Système, Clair, Sombre), la couleur d'accent (Jaune par défaut, ou une autre de `ACCENTS`)
 * et le fond de la fenêtre (uni par défaut, ou un dégradé de `BACKDROPS`, en version claire ou sombre).
 */
export function applyAppearance(theme: Theme, accent: Accent, backdrop: Backdrop): void {
  lastTheme = theme;
  lastAccent = accent;
  lastBackdrop = backdrop;
  const resolved = theme === 'system' ? (darkQuery.matches ? 'dark' : 'light') : theme;
  document.documentElement.dataset.theme = resolved;
  document.documentElement.dataset.accent = accent;
  document.documentElement.dataset.backdrop = backdrop;
}

// En thème Système, Plume suit Windows quand on passe du clair au sombre.
darkQuery.addEventListener('change', () => applyAppearance(lastTheme, lastAccent, lastBackdrop));
