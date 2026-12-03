import type { AppSnapshot, Settings, View } from './api';

/** Ce que les vues peuvent faire sur l'application. */
export interface App {
  /** Dernier état connu (réglages, clé enregistrée ou non, langue…). */
  readonly snap: AppSnapshot;
  /** Affiche une vue. Sans clé, c'est toujours le premier lancement. */
  go(view: View): void;
  /** Ferme les réglages : retour à la popup, ou masque Plume s'ils ont été ouverts depuis la zone de notification. */
  closeSettings(): void;
  /** Modifie et enregistre des réglages. */
  update(patch: Partial<Settings>): Promise<void>;
  /** Remplace l'état connu (après une commande qui renvoie un nouvel état). */
  setSnapshot(snap: AppSnapshot): void;
  /** Redessine la vue affichée (par exemple après un changement d'IA). */
  rerender(): void;
}
