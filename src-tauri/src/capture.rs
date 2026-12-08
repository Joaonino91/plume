//! Ce qui se passe après un Ctrl + C + C ou le raccourci de secours :
//! vérifier que ce n'est pas une app de mots de passe, lire la sélection copiée, retenir la fenêtre
//! d'origine (pour Remplacer), ouvrir la popup.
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

/// Ce que Plume a trouvé dans le presse-papiers après la copie.
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
enum Copied {
    /// Rien de nouveau : rien n'était sélectionné.
    Nothing,
    /// Marqué « à ne pas garder » par l'app d'origine (un mot de passe) : Plume ne l'a pas lu.
    Private,
    Text(Option<String>),
}

/// Lit le presse-papiers s'il a changé depuis `before` et s'il n'est pas marqué comme privé.
#[cfg(any(windows, target_os = "macos"))]
fn read_copied(before: u32) -> Copied {
    if sys::clipboard_sequence() == before {
        Copied::Nothing
    } else if clipboard_is_private() {
        Copied::Private
    } else {
        Copied::Text(sys::read_clipboard_text())
    }
}

// Windows : les formats « à ne pas garder » ; Mac : la marque `org.nspasteboard.ConcealedType`.
// Seule la liste des formats est lue, jamais le contenu.
#[cfg(any(windows, target_os = "macos"))]
fn clipboard_is_private() -> bool {
    sys::clipboard_is_private()
}

/// L'app au premier plan est-elle une app de mots de passe (exceptions.rs) ?
#[cfg(windows)]
fn is_password_app(hwnd: isize) -> bool {
    let (exe, title) = sys::window_app(hwnd);
    crate::exceptions::is_password_app(exe.as_deref(), title.as_deref())
}

// Mac : l'app au premier plan est reconnue par son identifiant (liste dans `hotkey/macos.rs`).
#[cfg(target_os = "macos")]
fn is_password_app(pid: isize) -> bool {
    sys::is_password_app(pid)
}

/// Ctrl + C + C (⌘ + C + C sur Mac) reconnu par le hook clavier.
#[cfg(any(windows, target_os = "macos"))]
pub fn on_double_copy(app: &AppHandle, trigger: sys::Trigger) {
    // Ctrl + C + C à l'intérieur de Plume, ou dans une app de mots de passe, ne déclenche rien.
    if sys::is_own_window(trigger.foreground) || is_password_app(trigger.foreground) {
        return;
    }
    thread::sleep(CLIPBOARD_SETTLE);
    // Si le presse-papiers n'a pas bougé depuis le premier Ctrl + C, rien n'était sélectionné :
    // on n'affiche pas un vieux texte copié il y a longtemps.
    open_popup(app, trigger.foreground, read_copied(trigger.clipboard_seq_before));
}

/// Raccourci de secours (Alt + Shift + T par défaut) : copie la sélection à la place de l'utilisateur.
#[cfg(any(windows, target_os = "macos"))]
pub fn on_fallback_shortcut(app: &AppHandle) {
    let foreground = sys::foreground_window();
    if sys::is_own_window(foreground) {
        window::show(app, window::View::Popup);
        return;
    }
    // Dans une app de mots de passe, Plume n'envoie même pas Ctrl + C.
    if is_password_app(foreground) {
        return;
    }
    // Attendre que l'utilisateur ait lâché Alt et Shift, sinon l'app recevrait Ctrl + Alt + Shift + C.
    sys::wait_modifiers_released();
    let before = sys::clipboard_sequence();
    sys::send_ctrl_c();
    thread::sleep(CLIPBOARD_SETTLE);
    open_popup(app, foreground, read_copied(before));
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn on_fallback_shortcut(app: &AppHandle) {
    window::show(app, window::View::Popup);
}

#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
fn open_popup(app: &AppHandle, source: isize, copied: Copied) {
    if let Some(state) = app.try_state::<AppState>() {
        state.set_source_window(Some(source));
    }
    let (text, private) = match copied {
        Copied::Nothing => (None, false),
        Copied::Private => (None, true),
        Copied::Text(text) => (text.filter(|t| !t.trim().is_empty()), false),
    };
    window::show_capture(app, text, private);
}
