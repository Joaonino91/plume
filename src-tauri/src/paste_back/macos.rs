//! Partie macOS de Copier et Remplacer : écrire dans le presse-papiers. Le premier plan et ⌘ + V
//! sont dans `hotkey/macos.rs`, avec les autres touches simulées.

use objc2::{
    msg_send,
    rc::autoreleasepool,
    runtime::{AnyObject, Bool},
};

use crate::hotkey::macos::{general_pasteboard, ns_string, TEXT_TYPE};

/// Posé à côté d'un contenu de passage : les gestionnaires de presse-papiers qui suivent la
/// convention de nspasteboard.org ne le gardent pas dans leur historique.
const TRANSIENT_TYPE: &str = "org.nspasteboard.TransientType";

/// Écrit un texte dans le presse-papiers. `transient` : contenu de passage (Remplacer qui remet
/// ensuite l'ancien contenu), gardé hors de l'historique des gestionnaires de presse-papiers.
pub fn write_clipboard(text: &str, transient: bool) -> bool {
    autoreleasepool(|_| unsafe {
        let pasteboard = general_pasteboard();
        if pasteboard.is_null() {
            return false;
        }
        let _: isize = msg_send![pasteboard, clearContents];
        let text = ns_string(text);
        let written: Bool = msg_send![pasteboard, setString: text, forType: ns_string(TEXT_TYPE)];
        if transient {
            let empty: *mut AnyObject = ns_string("");
            let _: Bool = msg_send![pasteboard, setString: empty, forType: ns_string(TRANSIENT_TYPE)];
        }
        written.as_bool()
    })
}
