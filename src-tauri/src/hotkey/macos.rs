//! Partie macOS de la détection : écoute du clavier en lecture seule, presse-papiers, premier plan.
//!
//! L'écoute est un `CGEventTap` en lecture seule (autorisation « Surveillance de l'entrée ») :
//! elle ne peut ni bloquer, ni modifier, ni ajouter une touche. macOS lui fait passer toutes les
//! touches ; Plume les ignore toutes sauf ⌘ et C, et n'en garde aucune. Elle tourne sur un fil
//! d'exécution à elle et passe la main au reste de Plume par un canal.
//!
//! Recoller (⌘ + V) et le raccourci de secours (⌘ + C) envoient des touches : macOS demande pour ça
//! l'autorisation « Accessibilité ». Sans elle, Remplacer se contente de copier.
//!
//! Sur Mac, les champs `foreground` et `source_window` de Plume gardent le numéro de processus
//! de l'app d'origine (pid), là où Windows garde sa fenêtre.

use std::{
    ffi::{c_char, c_void, CStr, CString},
    process::Command,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicPtr, Ordering},
        mpsc, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};

use objc2::{
    class, msg_send,
    rc::autoreleasepool,
    runtime::{AnyObject, Bool},
};

use super::{Detector, Key, KeyEvent, Outcome, PLUME_INPUT_MARKER};

type CFTypeRef = *const c_void;
type CFStringRef = *const c_void;
type CFDictionaryRef = *const c_void;
type CFMachPortRef = *mut c_void;
type CFRunLoopRef = *mut c_void;
type CFRunLoopSourceRef = *mut c_void;
type CGEventRef = *mut c_void;
type CGEventSourceRef = *mut c_void;
type CGEventTapProxy = *mut c_void;
type TapCallback = unsafe extern "C" fn(CGEventTapProxy, u32, CGEventRef, *mut c_void) -> CGEventRef;

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        events_of_interest: u64,
        callback: TapCallback,
        user_info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
    fn CGEventGetIntegerValueField(event: CGEventRef, field: u32) -> i64;
    fn CGEventSetIntegerValueField(event: CGEventRef, field: u32, value: i64);
    fn CGEventGetFlags(event: CGEventRef) -> u64;
    fn CGEventSetFlags(event: CGEventRef, flags: u64);
    fn CGEventSourceCreate(state: i32) -> CGEventSourceRef;
    fn CGEventSourceSetUserData(source: CGEventSourceRef, data: i64);
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventCreateKeyboardEvent(source: CGEventSourceRef, keycode: u16, key_down: bool) -> CGEventRef;
    fn CGEventPost(tap: u32, event: CGEventRef);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFRunLoopCommonModes: CFStringRef;
    fn CFMachPortCreateRunLoopSource(allocator: *const c_void, port: CFMachPortRef, order: isize) -> CFRunLoopSourceRef;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopAddSource(run_loop: CFRunLoopRef, source: CFRunLoopSourceRef, mode: CFStringRef);
    fn CFRunLoopRun();
    fn CFRelease(object: CFTypeRef);
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    static kAXTrustedCheckOptionPrompt: CFStringRef;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
}

// Où et comment écouter (CGEventTapLocation, CGEventTapPlacement, CGEventTapOptions).
const SESSION_EVENT_TAP: u32 = 1;
const HID_EVENT_TAP: u32 = 0;
const HEAD_INSERT: u32 = 0;
const LISTEN_ONLY: u32 = 1;

// Événements clavier (CGEventType).
const KEY_DOWN: u32 = 10;
const KEY_UP: u32 = 11;
const FLAGS_CHANGED: u32 = 12;
/// macOS coupe l'écoute si elle répond trop lentement ou si l'utilisateur la bloque : on la relance.
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;

// Champs lus sur un événement (CGEventField).
const FIELD_AUTOREPEAT: u32 = 8;
const FIELD_KEYCODE: u32 = 9;
const FIELD_USER_DATA: u32 = 42;

// Touches enfoncées (CGEventFlags).
const FLAG_SHIFT: u64 = 0x0002_0000;
const FLAG_CONTROL: u64 = 0x0004_0000;
const FLAG_OPTION: u64 = 0x0008_0000;
const FLAG_COMMAND: u64 = 0x0010_0000;
const MODIFIERS: u64 = FLAG_SHIFT | FLAG_CONTROL | FLAG_OPTION | FLAG_COMMAND;

// Codes des touches, d'après leur place sur le clavier : C et V sont au même endroit
// en QWERTY, AZERTY et QWERTZ.
const KEYCODE_C: i64 = 0x08;
const KEYCODE_V: u16 = 0x09;
const KEYCODE_COMMAND: i64 = 0x37;
const KEYCODE_RIGHT_COMMAND: i64 = 0x36;

// États des touches (CGEventSourceStateID).
const COMBINED_SESSION_STATE: i32 = 0;
const HID_SYSTEM_STATE: i32 = 1;

/// NSApplicationActivateIgnoringOtherApps : sans effet depuis macOS 14, utile avant.
const ACTIVATE_IGNORING_OTHER_APPS: usize = 1 << 1;

/// Le texte dans le presse-papiers de macOS (NSPasteboardTypeString).
pub(crate) const TEXT_TYPE: &str = "public.utf8-plain-text";

/// Marque « mot de passe » que les apps de mots de passe (1Password, KeePassXC…) posent à côté de
/// ce qu'elles copient, selon la convention de nspasteboard.org.
const CONCEALED_TYPE: &str = "org.nspasteboard.ConcealedType";

/// Sans l'autorisation, Plume vérifie toutes les 2 secondes si l'utilisateur l'a donnée.
const RETRY: Duration = Duration::from_secs(2);

/// Ce que l'écoute envoie quand elle reconnaît ⌘ + C + C.
#[derive(Debug, Clone, Copy)]
pub struct Trigger {
    /// App au premier plan au moment du déclenchement (son pid, pour Remplacer).
    pub foreground: isize,
    /// Numéro du presse-papiers au premier ⌘ + C. S'il n'a pas bougé, rien n'a été copié.
    pub clipboard_seq_before: u32,
}

/// Un appui ou un relâchement de ⌘ ou de C, passé par l'écoute au fil de détection.
struct Pressed {
    event: KeyEvent,
    /// Répétition automatique d'une touche maintenue.
    repeat: bool,
}

static KEYS: OnceLock<mpsc::Sender<Pressed>> = OnceLock::new();
static TAP: AtomicPtr<c_void> = AtomicPtr::new(null_mut());

/// Démarre l'écoute du clavier. `on_trigger` est appelé sur un autre fil d'exécution à chaque
/// ⌘ + C + C, pour que l'écoute rende la main tout de suite.
pub fn start(on_trigger: impl Fn(Trigger) + Send + 'static) {
    let (keys_tx, keys_rx) = mpsc::channel::<Pressed>();
    if KEYS.set(keys_tx).is_err() {
        return; // déjà démarré
    }
    let (triggers_tx, triggers_rx) = mpsc::channel::<Trigger>();
    let _ = thread::Builder::new()
        .name("plume-declenchement".into())
        .spawn(move || {
            for trigger in triggers_rx {
                on_trigger(trigger);
            }
        });
    let _ = thread::Builder::new()
        .name("plume-detection".into())
        .spawn(move || detect(keys_rx, triggers_tx));
    let _ = thread::Builder::new().name("plume-ecoute-clavier".into()).spawn(listen);
}

/// Fait passer les touches reçues par le détecteur commun (`hotkey/mod.rs`).
fn detect(keys: mpsc::Receiver<Pressed>, triggers: mpsc::Sender<Trigger>) {
    let mut detector = Detector::new();
    let mut seq_at_first_press = 0;
    for Pressed { event, repeat } in keys {
        if repeat {
            // Touche maintenue : jamais comptée.
            continue;
        }
        if event.key == Key::C && event.down {
            // Un vrai nouvel appui sur C (pas une répétition) : le C a été relâché avant, même si
            // macOS n'a pas transmis le relâchement pendant que ⌘ était enfoncé.
            detector.on_key(KeyEvent { down: false, ..event }, super::delay());
        }
        match detector.on_key(event, super::delay()) {
            Outcome::FirstPress => seq_at_first_press = clipboard_sequence(),
            Outcome::DoubleCopy if !super::is_paused() => {
                let _ = triggers.send(Trigger {
                    foreground: foreground_window(),
                    clipboard_seq_before: seq_at_first_press,
                });
            }
            _ => {}
        }
    }
}

/// Fil de l'écoute : attend l'autorisation, crée l'écoute et fait tourner sa boucle.
fn listen() {
    let mask = (1u64 << KEY_DOWN) | (1u64 << KEY_UP) | (1u64 << FLAGS_CHANGED);
    loop {
        if input_monitoring_granted() {
            unsafe {
                let tap = CGEventTapCreate(SESSION_EVENT_TAP, HEAD_INSERT, LISTEN_ONLY, mask, tap_callback, null_mut());
                if !tap.is_null() {
                    let source = CFMachPortCreateRunLoopSource(null(), tap, 0);
                    if !source.is_null() {
                        TAP.store(tap, Ordering::Release);
                        CFRunLoopAddSource(CFRunLoopGetCurrent(), source, kCFRunLoopCommonModes);
                        CGEventTapEnable(tap, true);
                        CFRunLoopRun();
                        TAP.store(null_mut(), Ordering::Release);
                        CFRelease(source);
                    }
                    CFRelease(tap);
                }
            }
        }
        thread::sleep(RETRY);
    }
}

unsafe extern "C" fn tap_callback(_proxy: CGEventTapProxy, kind: u32, event: CGEventRef, _info: *mut c_void) -> CGEventRef {
    match kind {
        TAP_DISABLED_BY_TIMEOUT | TAP_DISABLED_BY_USER_INPUT => {
            let tap = TAP.load(Ordering::Acquire);
            if !tap.is_null() {
                CGEventTapEnable(tap, true);
            }
        }
        KEY_DOWN | KEY_UP | FLAGS_CHANGED => {
            let keycode = CGEventGetIntegerValueField(event, FIELD_KEYCODE);
            let key = match (kind, keycode) {
                (KEY_DOWN | KEY_UP, KEYCODE_C) => Some(Key::C),
                (FLAGS_CHANGED, KEYCODE_COMMAND | KEYCODE_RIGHT_COMMAND) => Some(Key::Ctrl),
                // Toutes les autres touches : ni lues, ni gardées.
                _ => None,
            };
            if let Some(key) = key {
                let flags = CGEventGetFlags(event);
                let down = match kind {
                    KEY_DOWN => true,
                    KEY_UP => false,
                    _ => flags & FLAG_COMMAND != 0,
                };
                let pressed = Pressed {
                    event: KeyEvent {
                        key,
                        down,
                        at: Instant::now(),
                        // Sur Mac, ⌘ joue le rôle de Ctrl.
                        ctrl_held: flags & FLAG_COMMAND != 0,
                        other_modifiers: flags & (FLAG_SHIFT | FLAG_CONTROL | FLAG_OPTION) != 0,
                        from_plume: CGEventGetIntegerValueField(event, FIELD_USER_DATA) == PLUME_INPUT_MARKER as i64,
                    },
                    repeat: kind == KEY_DOWN && CGEventGetIntegerValueField(event, FIELD_AUTOREPEAT) != 0,
                };
                if let Some(keys) = KEYS.get() {
                    let _ = keys.send(pressed);
                }
            }
        }
        _ => {}
    }
    // En lecture seule, macOS ignore ce qui est renvoyé : la touche passe telle quelle.
    event
}

/// L'utilisateur a-t-il donné l'autorisation « Surveillance de l'entrée » ?
pub fn input_monitoring_granted() -> bool {
    unsafe { CGPreflightListenEventAccess() }
}

/// L'utilisateur a-t-il donné l'autorisation « Accessibilité » (pour Remplacer) ?
pub fn accessibility_granted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Demande une autorisation : macOS ajoute Plume à la liste (et affiche sa propre alerte la
/// première fois), puis Plume ouvre la bonne page de Réglages Système.
pub fn ask_permission(kind: &str) {
    let pane = match kind {
        "input" => {
            unsafe { CGRequestListenEventAccess() };
            "Privacy_ListenEvent"
        }
        "accessibility" => {
            autoreleasepool(|_| unsafe {
                let yes: *mut AnyObject = msg_send![class!(NSNumber), numberWithBool: Bool::YES];
                let key = kAXTrustedCheckOptionPrompt.cast_mut().cast::<AnyObject>();
                let options: *mut AnyObject = msg_send![class!(NSDictionary), dictionaryWithObject: yes, forKey: key];
                AXIsProcessTrustedWithOptions(options.cast_const().cast());
            });
            "Privacy_Accessibility"
        }
        _ => return,
    };
    let url = format!("x-apple.systempreferences:com.apple.preference.security?{pane}");
    thread::spawn(move || {
        let _ = Command::new("/usr/bin/open").arg(url).status();
    });
}

/// Le presse-papiers général de macOS.
pub(crate) unsafe fn general_pasteboard() -> *mut AnyObject {
    msg_send![class!(NSPasteboard), generalPasteboard]
}

/// Une chaîne Objective-C (libérée avec le bassin d'autorelease en cours).
pub(crate) unsafe fn ns_string(text: &str) -> *mut AnyObject {
    let text = CString::new(text.replace('\0', "")).unwrap_or_default();
    msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()]
}

/// Numéro qui change à chaque écriture dans le presse-papiers, par n'importe quelle app.
pub fn clipboard_sequence() -> u32 {
    autoreleasepool(|_| unsafe {
        let pasteboard = general_pasteboard();
        if pasteboard.is_null() {
            return 0;
        }
        let count: isize = msg_send![pasteboard, changeCount];
        count as u32
    })
}

/// Lit le texte du presse-papiers.
pub fn read_clipboard_text() -> Option<String> {
    autoreleasepool(|_| unsafe {
        let pasteboard = general_pasteboard();
        if pasteboard.is_null() {
            return None;
        }
        let text: *mut AnyObject = msg_send![pasteboard, stringForType: ns_string(TEXT_TYPE)];
        if text.is_null() {
            return None;
        }
        let utf8: *const c_char = msg_send![text, UTF8String];
        if utf8.is_null() {
            return None;
        }
        Some(CStr::from_ptr(utf8).to_string_lossy().into_owned())
    })
}

/// Le texte copié porte la marque « mot de passe » (`org.nspasteboard.ConcealedType`) que les apps
/// de mots de passe mettent sur ce qu'elles copient, pour les historiques et les outils comme Plume.
/// Seule la liste des types est lue, jamais le contenu.
pub fn clipboard_is_private() -> bool {
    autoreleasepool(|_| unsafe {
        let pasteboard = general_pasteboard();
        if pasteboard.is_null() {
            return false;
        }
        let types: *mut AnyObject = msg_send![pasteboard, types];
        if types.is_null() {
            return false;
        }
        let concealed: Bool = msg_send![types, containsObject: ns_string(CONCEALED_TYPE)];
        concealed.as_bool()
    })
}

/// L'app au premier plan (son pid), 0 si macOS ne le dit pas.
pub fn foreground_window() -> isize {
    autoreleasepool(|_| unsafe {
        let workspace: *mut AnyObject = msg_send![class!(NSWorkspace), sharedWorkspace];
        if workspace.is_null() {
            return 0;
        }
        let app: *mut AnyObject = msg_send![workspace, frontmostApplication];
        if app.is_null() {
            return 0;
        }
        let pid: i32 = msg_send![app, processIdentifier];
        pid as isize
    })
}

/// L'app est-elle Plume ? (⌘ + C + C à l'intérieur de Plume ne déclenche rien.)
pub fn is_own_window(pid: isize) -> bool {
    pid == std::process::id() as isize
}

/// Attend que l'utilisateur ait relâché ⌘, ⌥, ⌃ et ⇧ (au plus 1 s, par pas de 10 ms).
/// Sinon l'app recevrait par exemple ⌘ + ⌥ + ⇧ + C, et rien ne serait copié.
pub fn wait_modifiers_released() {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1) && unsafe { CGEventSourceFlagsState(COMBINED_SESSION_STATE) } & MODIFIERS != 0 {
        thread::sleep(Duration::from_millis(10));
    }
}

/// Envoie ⌘ + une touche à l'app au premier plan, marqué pour que l'écoute de Plume l'ignore.
/// Sans l'autorisation « Accessibilité », macOS jette ces touches sans rien dire.
fn send_command_shortcut(keycode: u16) {
    unsafe {
        let source = CGEventSourceCreate(HID_SYSTEM_STATE);
        if !source.is_null() {
            CGEventSourceSetUserData(source, PLUME_INPUT_MARKER as i64);
        }
        for down in [true, false] {
            let event = CGEventCreateKeyboardEvent(source, keycode, down);
            if event.is_null() {
                continue;
            }
            CGEventSetFlags(event, FLAG_COMMAND);
            CGEventSetIntegerValueField(event, FIELD_USER_DATA, PLUME_INPUT_MARKER as i64);
            CGEventPost(HID_EVENT_TAP, event);
            CFRelease(event);
            thread::sleep(Duration::from_millis(8));
        }
        if !source.is_null() {
            CFRelease(source);
        }
    }
}

/// Envoie ⌘ + C à l'app au premier plan (raccourci de secours).
pub fn send_ctrl_c() {
    send_command_shortcut(KEYCODE_C as u16);
}

/// Envoie ⌘ + V à l'app au premier plan (Remplacer).
pub fn send_ctrl_v() {
    send_command_shortcut(KEYCODE_V);
}

/// L'app d'origine tourne-t-elle encore ? (L'utilisateur a pu la quitter entre-temps.)
pub fn is_window(pid: isize) -> bool {
    pid > 0
        && autoreleasepool(|_| unsafe {
            let app: *mut AnyObject =
                msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid as i32];
            if app.is_null() {
                return false;
            }
            let terminated: Bool = msg_send![app, isTerminated];
            !terminated.as_bool()
        })
}

/// Redonne le premier plan à l'app d'origine, puis attend qu'elle l'ait (au plus 500 ms).
pub fn bring_to_front(pid: isize) {
    if pid <= 0 {
        return;
    }
    autoreleasepool(|_| unsafe {
        let app: *mut AnyObject =
            msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid as i32];
        if !app.is_null() {
            let _: Bool = msg_send![app, activateWithOptions: ACTIVATE_IGNORING_OTHER_APPS];
        }
    });
    let start = Instant::now();
    while !is_foreground(pid) && start.elapsed() < Duration::from_millis(500) {
        thread::sleep(Duration::from_millis(10));
    }
}

/// L'app d'origine est-elle au premier plan ? (Remplacer ne colle que dans celle-là.)
pub fn is_foreground(pid: isize) -> bool {
    pid > 0 && foreground_window() == pid
}

/// Apps de mots de passe, par leur identifiant : dans ces apps, ⌘ + C + C et le raccourci de
/// secours ne font rien (comme `exceptions.rs` sous Windows). En minuscules.
const PASSWORD_APPS: &[&str] = &[
    "com.1password.1password",    // 1Password 8
    "com.agilebits.onepassword7", // 1Password 7
    "com.bitwarden.desktop",
    "org.keepassxc.keepassxc",
    "com.hicknhacksoftware.macpass",
    "com.keepersecurity.passwordmanager",
    "com.apple.passwords",      // Mots de passe, l'app d'Apple
    "com.apple.keychainaccess", // Trousseau d'accès
];

/// L'app (son pid) est-elle une app de mots de passe ? Seul son identifiant est lu, au
/// déclenchement : rien n'est gardé ni envoyé.
pub fn is_password_app(pid: isize) -> bool {
    bundle_id(pid).is_some_and(|id| is_password_bundle(&id))
}

fn is_password_bundle(id: &str) -> bool {
    PASSWORD_APPS.contains(&id.to_lowercase().as_str())
}

/// L'identifiant d'une app (« com.1password.1password »), `None` si macOS ne le dit pas.
fn bundle_id(pid: isize) -> Option<String> {
    if pid <= 0 {
        return None;
    }
    autoreleasepool(|_| unsafe {
        let app: *mut AnyObject =
            msg_send![class!(NSRunningApplication), runningApplicationWithProcessIdentifier: pid as i32];
        if app.is_null() {
            return None;
        }
        let id: *mut AnyObject = msg_send![app, bundleIdentifier];
        if id.is_null() {
            return None;
        }
        let utf8: *const c_char = msg_send![id, UTF8String];
        if utf8.is_null() {
            return None;
        }
        Some(CStr::from_ptr(utf8).to_string_lossy().into_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_de_mots_de_passe_reconnues() {
        assert!(is_password_bundle("com.1password.1password"));
        assert!(is_password_bundle("com.bitwarden.desktop"));
        // Sans tenir compte des majuscules.
        assert!(is_password_bundle("org.keepassxc.KeePassXC"));
        assert!(is_password_bundle("com.hicknhacksoftware.MacPass"));
        assert!(is_password_bundle("com.apple.Passwords"));
    }

    #[test]
    fn les_autres_apps_ne_sont_pas_touchees() {
        assert!(!is_password_bundle("com.apple.TextEdit"));
        assert!(!is_password_bundle("com.google.Chrome"));
        assert!(!is_password_bundle("com.microsoft.Word"));
        // Un identifiant doit être exact.
        assert!(!is_password_bundle("com.bitwarden.desktop.helper"));
        assert!(!is_password_bundle(""));
    }

    #[test]
    fn pas_de_premier_plan_sans_app() {
        assert!(!is_foreground(0));
        assert!(!is_password_app(0));
    }
}
