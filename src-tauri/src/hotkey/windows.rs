//! Partie Windows de la détection : hook clavier bas niveau, presse-papiers, premier plan.
//!
//! Le hook tourne sur un fil d'exécution à lui, avec sa boucle de messages. Il ne bloque jamais
//! une touche (toujours `CallNextHookEx`), reste ultra rapide et passe la main au reste de Plume
//! par un canal. Il ne regarde que Ctrl et C : toutes les autres touches passent sans être lues.

use std::{
    cell::{Cell, RefCell},
    ptr::{null, null_mut},
    sync::{mpsc, OnceLock},
    thread,
    time::{Duration, Instant},
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM},
    System::{
        DataExchange::{
            CloseClipboard, GetClipboardData, GetClipboardSequenceNumber, IsClipboardFormatAvailable,
            OpenClipboard, RegisterClipboardFormatW,
        },
        LibraryLoader::GetModuleHandleW,
        Memory::{GlobalLock, GlobalSize, GlobalUnlock},
        Threading::{
            AttachThreadInput, GetCurrentProcessId, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
            PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        },
    },
    UI::{
        Input::KeyboardAndMouse::{
            GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
        },
        WindowsAndMessaging::{
            BringWindowToTop, CallNextHookEx, DispatchMessageW, GetForegroundWindow, GetMessageW,
            GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, SetForegroundWindow, SetWindowsHookExW,
            ShowWindow, TranslateMessage, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, MSG,
            SW_RESTORE, WH_KEYBOARD_LL, WM_KEYDOWN, WM_SYSKEYDOWN,
        },
    },
};

use super::{Detector, Key, KeyEvent, Outcome, PLUME_INPUT_MARKER};

const VK_C: u16 = 0x43;
const VK_V: u16 = 0x56;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_MENU: u16 = 0x12;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;
const VK_LCONTROL: u16 = 0xA2;
const VK_RCONTROL: u16 = 0xA3;
const CF_UNICODETEXT: u32 = 13;
/// Au-delà (en caractères UTF-16, environ 4 Mo), Plume ne lit pas le texte copié. C'est la limite
/// de Copier et Remplacer, et 20 fois plus que ce que Plume accepte d'envoyer à une IA.
const MAX_CLIPBOARD_UNITS: usize = 2_000_000;

/// Ce que le hook envoie quand il reconnaît Ctrl + C + C.
#[derive(Debug, Clone, Copy)]
pub struct Trigger {
    /// Fenêtre au premier plan au moment du déclenchement (pour Remplacer).
    pub foreground: isize,
    /// Numéro du presse-papiers juste avant le premier Ctrl + C. S'il n'a pas bougé, rien n'a été copié.
    pub clipboard_seq_before: u32,
}

static TRIGGERS: OnceLock<mpsc::Sender<Trigger>> = OnceLock::new();

thread_local! {
    static DETECTOR: RefCell<Detector> = const { RefCell::new(Detector::new()) };
    static SEQ_AT_FIRST_PRESS: Cell<u32> = const { Cell::new(0) };
}

fn key_down(vk: u16) -> bool {
    (unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000) != 0
}

fn other_modifiers_down() -> bool {
    key_down(VK_SHIFT) || key_down(VK_MENU) || key_down(VK_LWIN) || key_down(VK_RWIN)
}

/// Installe le hook clavier. `on_trigger` est appelé sur un autre fil d'exécution à chaque Ctrl + C + C,
/// pour que le hook rende la main tout de suite.
pub fn start(on_trigger: impl Fn(Trigger) + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    if TRIGGERS.set(tx).is_err() {
        return; // déjà démarré
    }
    let _ = thread::Builder::new()
        .name("plume-declenchement".into())
        .spawn(move || {
            for trigger in rx {
                on_trigger(trigger);
            }
        });
    let _ = thread::Builder::new().name("plume-hook-clavier".into()).spawn(|| unsafe {
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), GetModuleHandleW(null()), 0);
        if hook.is_null() {
            return;
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    });
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = &*(lparam as *const KBDLLHOOKSTRUCT);
        let key = match info.vkCode {
            vk if vk == u32::from(VK_C) => Some(Key::C),
            vk if vk == u32::from(VK_LCONTROL) || vk == u32::from(VK_RCONTROL) || vk == u32::from(VK_CONTROL) => {
                Some(Key::Ctrl)
            }
            // Toutes les autres touches : ni lues, ni gardées.
            _ => None,
        };
        if let Some(key) = key {
            let message = wparam as u32;
            let event = KeyEvent {
                key,
                down: message == WM_KEYDOWN || message == WM_SYSKEYDOWN,
                at: Instant::now(),
                ctrl_held: key_down(VK_CONTROL),
                other_modifiers: other_modifiers_down(),
                from_plume: info.dwExtraInfo == PLUME_INPUT_MARKER,
            };
            let outcome = DETECTOR.with(|d| d.try_borrow_mut().map(|mut d| d.on_key(event, super::delay())));
            match outcome {
                Ok(Outcome::FirstPress) => SEQ_AT_FIRST_PRESS.with(|s| s.set(GetClipboardSequenceNumber())),
                Ok(Outcome::DoubleCopy) if !super::is_paused() => {
                    if let Some(tx) = TRIGGERS.get() {
                        let _ = tx.send(Trigger {
                            foreground: GetForegroundWindow() as isize,
                            clipboard_seq_before: SEQ_AT_FIRST_PRESS.with(Cell::get),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

/// Numéro qui change à chaque écriture dans le presse-papiers, par n'importe quelle app.
pub fn clipboard_sequence() -> u32 {
    unsafe { GetClipboardSequenceNumber() }
}

/// Lit le texte du presse-papiers, en réessayant quelques fois s'il est verrouillé par une autre app.
pub fn read_clipboard_text() -> Option<String> {
    for _ in 0..8 {
        unsafe {
            if OpenClipboard(null_mut()) != 0 {
                let text = read_open_clipboard();
                CloseClipboard();
                return text;
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
    None
}

unsafe fn read_open_clipboard() -> Option<String> {
    if IsClipboardFormatAvailable(CF_UNICODETEXT) == 0 {
        return None;
    }
    let handle = GetClipboardData(CF_UNICODETEXT);
    if handle.is_null() {
        return None;
    }
    // On ne lit jamais au-delà du bloc de mémoire, même si l'app a oublié le caractère de fin.
    let units = GlobalSize(handle) / 2;
    let ptr = GlobalLock(handle) as *const u16;
    if ptr.is_null() {
        return None;
    }
    let block = std::slice::from_raw_parts(ptr, units);
    let len = utf16_text_len(block);
    let text = (len <= MAX_CLIPBOARD_UNITS).then(|| String::from_utf16_lossy(&block[..len]));
    GlobalUnlock(handle);
    text
}

/// Longueur du texte dans un bloc UTF-16 : jusqu'au premier caractère nul, sinon tout le bloc.
fn utf16_text_len(block: &[u16]) -> usize {
    block.iter().position(|&unit| unit == 0).unwrap_or(block.len())
}

/// Le texte copié porte la marque « à ne pas garder » que les apps de mots de passe (KeePass, par
/// exemple) mettent sur ce qu'elles copient, pour les historiques et les outils comme Plume.
/// Pas `CanIncludeInClipboardHistory` : la navigation privée de Chrome la met sur tout texte copié.
/// Seule la présence de la marque compte : son contenu n'est pas lu.
pub fn clipboard_is_private() -> bool {
    ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore"].iter().any(|name| {
        let wide: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        let format = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        format != 0 && unsafe { IsClipboardFormatAvailable(format) } != 0
    })
}

/// L'app d'une fenêtre : le nom de son exe (« KeePass.exe ») et le titre de la fenêtre.
/// Lus seulement au déclenchement, pour ne rien faire dans les apps de mots de passe (exceptions.rs).
pub fn window_app(hwnd: isize) -> (Option<String>, Option<String>) {
    (exe_name(hwnd), window_title(hwnd))
}

fn exe_name(hwnd: isize) -> Option<String> {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) };
    if pid == 0 {
        return None;
    }
    let mut buffer = [0u16; 1024];
    let mut size = buffer.len() as u32;
    let read = unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buffer.as_mut_ptr(), &mut size);
        CloseHandle(process);
        read
    };
    if read == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buffer[..(size as usize).min(buffer.len())]);
    path.rsplit(['\\', '/']).next().filter(|name| !name.is_empty()).map(str::to_string)
}

fn window_title(hwnd: isize) -> Option<String> {
    let mut buffer = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd as HWND, buffer.as_mut_ptr(), buffer.len() as i32) };
    (len > 0).then(|| String::from_utf16_lossy(&buffer[..(len as usize).min(buffer.len())]))
}

pub fn foreground_window() -> isize {
    unsafe { GetForegroundWindow() as isize }
}

/// La fenêtre appartient-elle à Plume ? (Ctrl + C + C à l'intérieur de Plume ne déclenche rien.)
pub fn is_own_window(hwnd: isize) -> bool {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) };
    pid != 0 && pid == unsafe { GetCurrentProcessId() }
}

/// Attend que l'utilisateur ait relâché Ctrl, Alt, Shift et Win (au plus 1 s, par pas de 10 ms).
/// Sinon l'app recevrait par exemple Ctrl + Alt + Shift + C, et rien ne serait copié.
pub fn wait_modifiers_released() {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(1)
        && (key_down(VK_CONTROL) || key_down(VK_SHIFT) || key_down(VK_MENU) || key_down(VK_LWIN) || key_down(VK_RWIN))
    {
        thread::sleep(Duration::from_millis(10));
    }
}

/// Envoie des touches à l'app au premier plan, marquées pour que le hook de Plume les ignore.
fn send_keys(keys: &[(u16, bool)]) {
    let inputs: Vec<INPUT> = keys
        .iter()
        .map(|&(vk, up)| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: PLUME_INPUT_MARKER,
                },
            },
        })
        .collect();
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

/// Envoie Ctrl + C à l'app au premier plan (raccourci de secours).
pub fn send_ctrl_c() {
    send_keys(&[(VK_CONTROL, false), (VK_C, false), (VK_C, true), (VK_CONTROL, true)]);
}

/// Envoie Ctrl + V à l'app au premier plan (Remplacer). Marqué comme les autres : le hook l'ignore.
pub fn send_ctrl_v() {
    send_keys(&[(VK_CONTROL, false), (VK_V, false), (VK_V, true), (VK_CONTROL, true)]);
}

/// La fenêtre existe-t-elle encore ? (L'utilisateur a pu fermer l'app d'origine entre-temps.)
pub fn is_window(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { IsWindow(hwnd as HWND) } != 0
}

/// Donne le premier plan à une fenêtre, malgré les restrictions de Windows :
/// restaurer si elle est réduite, `AttachThreadInput` puis `SetForegroundWindow`, et en dernier
/// recours appuyer puis relâcher Alt autour d'un nouvel essai.
pub fn bring_to_front(hwnd: isize) {
    unsafe {
        let hwnd = hwnd as HWND;
        if IsWindow(hwnd) == 0 {
            return;
        }
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        let foreground = GetForegroundWindow();
        if foreground == hwnd {
            return;
        }
        let foreground_thread = GetWindowThreadProcessId(foreground, null_mut());
        let me = GetCurrentThreadId();
        let attached = foreground_thread != 0 && foreground_thread != me && AttachThreadInput(me, foreground_thread, 1) != 0;
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        if attached {
            AttachThreadInput(me, foreground_thread, 0);
        }
        if GetForegroundWindow() != hwnd {
            send_keys(&[(VK_MENU, false)]);
            SetForegroundWindow(hwnd);
            send_keys(&[(VK_MENU, true)]);
        }
    }
}

/// La fenêtre est-elle au premier plan ? (Avant Ctrl + V, pour ne jamais coller ailleurs.)
pub fn is_foreground(hwnd: isize) -> bool {
    hwnd != 0 && unsafe { GetForegroundWindow() as isize } == hwnd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texte_lu_jusqu_au_caractere_nul() {
        let block: Vec<u16> = "Salut\0reste".encode_utf16().collect();
        assert_eq!(utf16_text_len(&block), 5);
        assert_eq!(utf16_text_len(&[0, 65]), 0);
        assert_eq!(utf16_text_len(&[]), 0);
    }

    #[test]
    fn sans_caractere_nul_la_lecture_s_arrete_au_bout_du_bloc() {
        let block: Vec<u16> = "Pas de fin".encode_utf16().collect();
        assert_eq!(utf16_text_len(&block), block.len());
    }
}
