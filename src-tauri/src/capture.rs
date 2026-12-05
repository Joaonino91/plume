//! Ce qui se passe après un Ctrl + C + C ou le raccourci de secours :
//! lire la sélection copiée, retenir la fenêtre d'origine (pour Remplacer), ouvrir la popup.
//! Le presse-papiers n'est lu qu'ici, au déclenchement.

use std::{thread, time::Duration};

use tauri::{AppHandle, Manager};

use crate::{state::AppState, window};

// La partie propre au système : hook clavier sur Windows, écoute du clavier sur Mac.
#[cfg(target_os = "macos")]
use crate::hotkey::macos as sys;
#[cfg(windows)]
use crate::hotkey::windows as sys;

/// Temps laissé à l'app pour remplir le presse-papiers (180 ms suffisent dans les apps testées).
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
const CLIPBOARD_SETTLE: Duration = Duration::from_millis(180);

/// Ctrl + C + C (⌘ + C + C sur Mac) reconnu par le hook clavier.
#[cfg(any(windows, target_os = "macos"))]
pub fn on_double_copy(app: &AppHandle, trigger: sys::Trigger) {
    // Ctrl + C + C à l'intérieur de Plume ne déclenche rien.
    if sys::is_own_window(trigger.foreground) {
        return;
    }
    thread::sleep(CLIPBOARD_SETTLE);
    // Si le presse-papiers n'a pas bougé depuis le premier Ctrl + C, rien n'était sélectionné :
    // on n'affiche pas un vieux texte copié il y a longtemps.
    let copied = sys::clipboard_sequence() != trigger.clipboard_seq_before;
    let text = if copied { sys::read_clipboard_text() } else { None };
    open_popup(app, trigger.foreground, text);
}

/// Raccourci de secours (Alt + Shift + T par défaut) : copie la sélection à la place de l'utilisateur.
#[cfg(any(windows, target_os = "macos"))]
pub fn on_fallback_shortcut(app: &AppHandle) {
    let foreground = sys::foreground_window();
    if sys::is_own_window(foreground) {
        window::show(app, window::View::Popup);
        return;
    }
    // Attendre que l'utilisateur ait lâché Alt et Shift, sinon l'app recevrait Ctrl + Alt + Shift + C.
    sys::wait_modifiers_released();
    let before = sys::clipboard_sequence();
    sys::send_ctrl_c();
    thread::sleep(CLIPBOARD_SETTLE);
    let copied = sys::clipboard_sequence() != before;
    let text = if copied { sys::read_clipboard_text() } else { None };
    open_popup(app, foreground, text);
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn on_fallback_shortcut(app: &AppHandle) {
    window::show(app, window::View::Popup);
}

#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn open_popup(app: &AppHandle, source: isize, text: Option<String>) {
    if let Some(state) = app.try_state::<AppState>() {
        state.set_source_window(Some(source));
    }
    window::show_capture(app, text.filter(|t| !t.trim().is_empty()));
}
