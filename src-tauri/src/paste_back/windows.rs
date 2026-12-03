//! Partie Windows de Copier et Remplacer : écrire dans le presse-papiers et savoir si l'app
//! d'origine tourne en administrateur. Le premier plan et Ctrl + V sont dans `hotkey/windows.rs`,
//! avec les autres touches simulées.

use std::{
    ffi::c_void,
    mem::size_of,
    ptr::null_mut,
    thread,
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, GlobalFree, HANDLE, HWND},
    Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY},
    System::{
        DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData},
        Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE},
        Threading::{GetCurrentProcessId, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION},
    },
    UI::WindowsAndMessaging::GetWindowThreadProcessId,
};

const CF_UNICODETEXT: u32 = 13;

/// Formats qui tiennent un contenu de passage hors de l'historique de Windows (Win + V),
/// du presse-papiers cloud et des gestionnaires de presse-papiers.
const PRIVATE_FORMATS: [&str; 3] = [
    "ExcludeClipboardContentFromMonitorProcessing",
    "CanIncludeInClipboardHistory",
    "CanUploadToCloudClipboard",
];

/// Écrit un texte dans le presse-papiers, en réessayant quelques fois s'il est verrouillé par
/// une autre app. `private` : contenu de passage, gardé hors de l'historique et du cloud.
pub fn write_clipboard(text: &str, private: bool) -> bool {
    for _ in 0..8 {
        unsafe {
            if OpenClipboard(null_mut()) != 0 {
                let written = fill_open_clipboard(text, private);
                CloseClipboard();
                return written;
            }
        }
        thread::sleep(Duration::from_millis(30));
    }
    false
}

unsafe fn fill_open_clipboard(text: &str, private: bool) -> bool {
    if EmptyClipboard() == 0 {
        return false;
    }
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let bytes = std::slice::from_raw_parts(wide.as_ptr().cast::<u8>(), wide.len() * 2);
    if !set_data(CF_UNICODETEXT, bytes) {
        return false;
    }
    if private {
        // Valeur 0 : « ne pas mettre dans l'historique », « ne pas envoyer dans le cloud ».
        // Le contenu du premier format est ignoré par Windows, seule sa présence compte.
        for name in PRIVATE_FORMATS {
            let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
            let format = RegisterClipboardFormatW(name.as_ptr());
            if format != 0 {
                set_data(format, &0u32.to_ne_bytes());
            }
        }
    }
    true
}

/// Copie des octets dans une mémoire globale et la confie au presse-papiers (qui la libérera).
unsafe fn set_data(format: u32, bytes: &[u8]) -> bool {
    let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1));
    if memory.is_null() {
        return false;
    }
    let target = GlobalLock(memory).cast::<u8>();
    if target.is_null() {
        GlobalFree(memory);
        return false;
    }
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), target, bytes.len());
    GlobalUnlock(memory);
    if SetClipboardData(format, memory).is_null() {
        GlobalFree(memory);
        return false;
    }
    true
}

/// L'app de cette fenêtre tourne-t-elle en administrateur, alors que Plume non ?
/// Dans ce cas Windows bloque les touches envoyées par Plume : Ctrl + V ne servirait à rien.
pub fn is_elevated_target(hwnd: isize) -> bool {
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd as HWND, &mut pid) };
    if pid == 0 {
        return false;
    }
    if process_elevated(unsafe { GetCurrentProcessId() }) == Some(true) {
        return false; // Plume lui-même est en administrateur : rien ne l'empêche de recoller.
    }
    // Si Windows refuse même de dire si l'app est en administrateur, c'est qu'elle l'est très probablement.
    process_elevated(pid).unwrap_or(true)
}

/// `None` : Windows refuse de répondre (droits insuffisants).
fn process_elevated(pid: u32) -> Option<bool> {
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if process.is_null() {
            return None;
        }
        let mut token: HANDLE = null_mut();
        let opened = OpenProcessToken(process, TOKEN_QUERY, &mut token);
        CloseHandle(process);
        if opened == 0 {
            return None;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut size = 0u32;
        let read = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast::<c_void>(),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        );
        CloseHandle(token);
        (read != 0).then_some(elevation.TokenIsElevated != 0)
    }
}
