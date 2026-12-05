use serde::Serialize;

/// Codes d'erreur envoyés à l'interface, qui les traduit (clés `error.*` des fichiers de traduction).
/// Ils ne contiennent jamais la clé API ni le texte de l'utilisateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// Le champ de la clé est vide.
    EmptyKey,
    /// Clé refusée par l'API (401, 403) ou de forme impossible.
    InvalidKey,
    /// Le compte n'a plus de crédits.
    NoCredits,
    /// Trop de requêtes (429).
    RateLimited,
    /// API surchargée (529) ou erreur serveur (5xx).
    Overloaded,
    /// Pas de réseau.
    Offline,
    /// Le coffre-fort du système refuse de lire ou d'écrire la clé.
    Keychain,
    /// Impossible d'écrire le fichier de réglages.
    Settings,
    /// Le modèle demandé n'existe pas chez le fournisseur (identifiant à vérifier dans les réglages avancés).
    ModelNotFound,
    /// Texte trop long pour l'IA.
    TooLong,
    /// L'IA a refusé de traiter le texte.
    Refused,
    /// Remplacer : l'app d'origine tourne en administrateur, Windows interdit d'y recoller.
    /// Le résultat a été copié à la place.
    #[cfg_attr(not(windows), allow(dead_code))]
    Elevated,
    /// Remplacer : pas d'app d'origine (texte collé à la main, ou app fermée entre-temps).
    /// Le résultat a été copié à la place.
    NoTarget,
    /// Remplacer, sur Mac : sans l'autorisation « Accessibilité », macOS ignore le ⌘ + V de Plume.
    /// Le résultat a été copié à la place.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Accessibility,
    /// Le presse-papiers est resté verrouillé par une autre app.
    Clipboard,
    /// Tout le reste.
    Unknown,
}
