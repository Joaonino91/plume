//! Raccourci de secours (Alt + Shift + T par défaut, réglable) : copie la sélection et ouvre Plume.

use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

/// Enregistre le raccourci de secours auprès de Windows, à la place du précédent.
/// Renvoie `false` si le raccourci est invalide ou déjà pris par une autre app.
pub fn register(app: &AppHandle, shortcut: &str) -> bool {
    let manager = app.global_shortcut();
    let _ = manager.unregister_all();
    match shortcut.parse::<Shortcut>() {
        Ok(parsed) => manager.register(parsed).is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_raccourcis_des_reglages_se_lisent() {
        for text in ["Alt+Shift+T", "Ctrl+Alt+P", "Ctrl+Shift+1", "Alt+F9", "Super+Alt+K"] {
            assert!(text.parse::<Shortcut>().is_ok(), "{text} illisible");
        }
    }
}
