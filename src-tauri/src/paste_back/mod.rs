//! Copier et Remplacer.
//!
//! Remplacer : mettre le résultat dans le presse-papiers, cacher Plume, redonner le premier plan
//! à l'app d'origine (retenue au Ctrl + C + C), puis lui envoyer Ctrl + V, seulement si elle est
//! bien revenue au premier plan (sinon rien n'est collé et Plume le dit). En option, remettre
//! ensuite l'ancien contenu du presse-papiers, sans encombrer l'historique de Windows (Win + V).
//!
//! Ce qui est propre à Windows est dans `windows.rs`. Copier et Remplacer ne déclenchent jamais
//! Plume : le hook ne réagit qu'à Ctrl + C, et le Ctrl + V envoyé par Plume est marqué.

#[cfg(windows)]
mod windows;
// Sur Mac : pas d'historique de Windows ni d'apps en administrateur, mais l'autorisation
// « Accessibilité », sans laquelle macOS ignore le ⌘ + V envoyé par Plume.
#[cfg(target_os = "macos")]
mod macos;

use std::time::Duration;

use tauri::AppHandle;

use crate::{error::ErrorCode, state::AppState};

/// Taille maximale d'un texte à copier ou recoller (bien au-delà de ce que renvoie une IA).
const MAX_CHARS: usize = 2_000_000;

/// Délais qui marchent dans les apps testées : presse-papiers rempli, puis 120 ms avant de rendre
/// le premier plan, puis 160 ms avant Ctrl + V.
#[cfg_attr(not(windows), allow(dead_code))]
const BEFORE_FOCUS: Duration = Duration::from_millis(120);
#[cfg_attr(not(windows), allow(dead_code))]
const BEFORE_PASTE: Duration = Duration::from_millis(160);
/// Certaines apps lisent le presse-papiers un peu après Ctrl + V : on attend avant de remettre
/// l'ancien contenu (au moins 500 ms, à valider dans Word et Chrome).
#[cfg_attr(not(windows), allow(dead_code))]
const BEFORE_RESTORE: Duration = Duration::from_millis(600);

/// Copier : met le résultat dans le presse-papiers, comme un Ctrl + C (il apparaît dans l'historique).
pub fn copy(text: &str) -> Result<(), ErrorCode> {
    check_length(text)?;
    platform_copy(text)
}

/// Remplacer : recolle le résultat dans l'app d'origine.
///
/// Sans app d'origine (texte collé à la main dans Plume, app fermée entre-temps) ou si elle tourne
/// en administrateur, le résultat est seulement copié et l'erreur le dit à l'interface.
pub fn replace(app: &AppHandle, state: &AppState, text: String) -> Result<(), ErrorCode> {
    check_length(&text)?;
    platform_replace(app, state, text)
}

fn check_length(text: &str) -> Result<(), ErrorCode> {
    if text.chars().count() > MAX_CHARS {
        return Err(ErrorCode::Unknown);
    }
    Ok(())
}

/// Les apps Windows attendent des fins de ligne « \r\n ». L'interface web, elle, n'a que des « \n ».
#[cfg_attr(not(windows), allow(dead_code))]
pub fn to_crlf(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 32);
    let mut previous = '\0';
    for c in text.chars() {
        if c == '\n' && previous != '\r' {
            out.push('\r');
        }
        out.push(c);
        previous = c;
    }
    out
}

#[cfg(windows)]
fn platform_copy(text: &str) -> Result<(), ErrorCode> {
    if windows::write_clipboard(&to_crlf(text), false) {
        Ok(())
    } else {
        Err(ErrorCode::Clipboard)
    }
}

#[cfg(windows)]
fn platform_replace(app: &AppHandle, state: &AppState, text: String) -> Result<(), ErrorCode> {
    use crate::hotkey::windows as keys;
    use tauri::Emitter;

    let text = to_crlf(&text);
    let target = state
        .source_window()
        .filter(|&hwnd| keys::is_window(hwnd) && !keys::is_own_window(hwnd));
    let Some(target) = target else {
        platform_copy(&text)?;
        return Err(ErrorCode::NoTarget);
    };
    // Windows empêche une app normale d'envoyer des touches à une app lancée en administrateur.
    if windows::is_elevated_target(target) {
        platform_copy(&text)?;
        return Err(ErrorCode::Elevated);
    }

    // L'ancien contenu n'est gardé que si l'option est cochée, et seulement s'il s'agit de texte.
    let previous = if state.settings().restore_clipboard { keys::read_clipboard_text() } else { None };
    // Quand l'ancien contenu sera remis, le résultat ne fait que passer : il reste hors de l'historique.
    if !windows::write_clipboard(&text, previous.is_some()) {
        return Err(ErrorCode::Clipboard);
    }
    let written = keys::clipboard_sequence();
    crate::window::hide(app);

    // La suite prend un peu moins d'une seconde : elle ne doit pas bloquer l'interface.
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(BEFORE_FOCUS);
        keys::bring_to_front(target);
        std::thread::sleep(BEFORE_PASTE);
        // Windows refuse parfois le premier plan : on réessaie une fois.
        if !keys::is_foreground(target) {
            keys::bring_to_front(target);
            std::thread::sleep(BEFORE_PASTE);
        }
        // Si l'utilisateur tient encore une touche (Ctrl, Shift…), l'app recevrait un autre raccourci.
        keys::wait_modifiers_released();
        // Jamais de Ctrl + V dans une autre fenêtre que celle d'origine : le résultat reste dans le
        // presse-papiers (l'ancien contenu n'est pas remis) et Plume revient le dire.
        if !keys::is_foreground(target) {
            crate::window::show(&app, crate::window::View::Popup);
            let _ = app.emit_to(crate::window::MAIN, "plume://replace-failed", ());
            return;
        }
        keys::send_ctrl_v();
        if let Some(previous) = previous {
            std::thread::sleep(BEFORE_RESTORE);
            // Si quelqu'un a copié autre chose entre-temps, on n'y touche pas.
            if keys::clipboard_sequence() == written {
                windows::write_clipboard(&previous, true);
            }
        }
    });
    Ok(())
}

#[cfg(target_os = "macos")]
fn platform_copy(text: &str) -> Result<(), ErrorCode> {
    if macos::write_clipboard(text, false) {
        Ok(())
    } else {
        Err(ErrorCode::Clipboard)
    }
}

/// Comme sur Windows, avec l'app d'origine retenue par son pid. Les apps Mac attendent des « \n ».
#[cfg(target_os = "macos")]
fn platform_replace(app: &AppHandle, state: &AppState, text: String) -> Result<(), ErrorCode> {
    use crate::hotkey::macos as keys;
    use tauri::Emitter;

    let target = state
        .source_window()
        .filter(|&pid| keys::is_window(pid) && !keys::is_own_window(pid));
    let Some(target) = target else {
        platform_copy(&text)?;
        return Err(ErrorCode::NoTarget);
    };
    // Sans l'autorisation « Accessibilité », macOS jetterait le ⌘ + V sans rien dire.
    if !keys::accessibility_granted() {
        platform_copy(&text)?;
        return Err(ErrorCode::Accessibility);
    }

    let previous = if state.settings().restore_clipboard { keys::read_clipboard_text() } else { None };
    if !macos::write_clipboard(&text, previous.is_some()) {
        return Err(ErrorCode::Clipboard);
    }
    let written = keys::clipboard_sequence();
    crate::window::hide(app);

    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(BEFORE_FOCUS);
        keys::bring_to_front(target);
        std::thread::sleep(BEFORE_PASTE);
        // macOS peut refuser le premier plan (une autre app a pris la main) : on réessaie une fois.
        if !keys::is_foreground(target) {
            keys::bring_to_front(target);
            std::thread::sleep(BEFORE_PASTE);
        }
        keys::wait_modifiers_released();
        // Jamais de ⌘ + V dans une autre app que celle d'origine : le résultat reste dans le
        // presse-papiers (l'ancien contenu n'est pas remis) et Plume revient le dire.
        if !keys::is_foreground(target) {
            crate::window::show(&app, crate::window::View::Popup);
            let _ = app.emit_to(crate::window::MAIN, "plume://replace-failed", ());
            return;
        }
        keys::send_ctrl_v();
        if let Some(previous) = previous {
            std::thread::sleep(BEFORE_RESTORE);
            if keys::clipboard_sequence() == written {
                macos::write_clipboard(&previous, true);
            }
        }
    });
    Ok(())
}

// Android : le presse-papiers et le retour du texte à l'app d'origine passent par android.rs.
#[cfg(target_os = "android")]
fn platform_copy(text: &str) -> Result<(), ErrorCode> {
    crate::android::copy(text)
}

#[cfg(target_os = "android")]
fn platform_replace(app: &AppHandle, _state: &AppState, text: String) -> Result<(), ErrorCode> {
    crate::android::replace(app, text)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "android")))]
fn platform_copy(_text: &str) -> Result<(), ErrorCode> {
    Err(ErrorCode::Unknown)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "android")))]
fn platform_replace(_app: &AppHandle, _state: &AppState, _text: String) -> Result<(), ErrorCode> {
    Err(ErrorCode::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fins_de_ligne_windows() {
        assert_eq!(to_crlf("un\ndeux\n"), "un\r\ndeux\r\n");
    }

    #[test]
    fn les_fins_de_ligne_deja_windows_ne_sont_pas_doublees() {
        assert_eq!(to_crlf("un\r\ndeux"), "un\r\ndeux");
        assert_eq!(to_crlf("un\r\ndeux\ntrois"), "un\r\ndeux\r\ntrois");
    }

    #[test]
    fn texte_sans_saut_de_ligne_intact() {
        assert_eq!(to_crlf("Bonjour, ça va ? 👋"), "Bonjour, ça va ? 👋");
        assert_eq!(to_crlf(""), "");
    }

    #[test]
    fn texte_trop_long_refuse() {
        assert!(check_length(&"a".repeat(MAX_CHARS)).is_ok());
        assert_eq!(check_length(&"a".repeat(MAX_CHARS + 1)), Err(ErrorCode::Unknown));
    }
}
