//! Plume sur Android.
//!
//! Le texte arrive par le menu qui s'affiche quand on sélectionne un texte (« Traduire avec Plume »
//! et « Corriger avec Plume » à côté de Copier) ou par Partager. Chacun ouvre un écran de Plume
//! transparent par-dessus l'app d'origine, où l'interface dessine une carte en bas de l'écran :
//! l'activité `ProcessTextActivity`, en Kotlin dans `gen/android`. Quand le texte sélectionné est modifiable,
//! Remplacer renvoie le résultat à l'app d'origine, qui le met à la place de la sélection.
//! L'icône de Plume ouvre l'activité principale, où l'on colle son texte à la main.
//!
//! Un seul écran de Plume à la fois : le Kotlin ferme l'ancien quand un nouveau s'ouvre, et la
//! fenêtre (l'interface web) passe au nouveau.
//!
//! Ni zone de notification, ni raccourci de secours, ni démarrage avec le téléphone : ici, les
//! modules `tray` et `shortcut` et le lanceur de démarrage ne font rien.

use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        OnceLock,
    },
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, RunEvent, WebviewWindow, Wry,
};

use crate::{
    error::ErrorCode,
    state::AppState,
    window::{self, View, MAIN},
};

/// Le pont vers le Kotlin (`PlumePlugin.kt`).
static KOTLIN: OnceLock<PluginHandle<Wry>> = OnceLock::new();

/// L'écran actuel vient du menu de sélection, sur un texte modifiable : Remplacer peut y renvoyer le résultat.
static CAN_REPLACE: AtomicBool = AtomicBool::new(false);

/// Temps laissé à Android pour fermer l'ancien écran de Plume avant d'ouvrir la fenêtre dans le nouveau.
const OLD_SCREEN_WAIT: Duration = Duration::from_millis(3000);
const OLD_SCREEN_STEP: Duration = Duration::from_millis(30);

/// Relie le Kotlin de Plume au cœur Rust.
pub fn init() -> TauriPlugin<Wry> {
    Builder::new("plume")
        .setup(|_app, api| {
            // Sans le Kotlin, Plume marche quand même : on colle son texte à la main et on copie le résultat.
            if let Ok(handle) = api.register_android_plugin("io.github.joaonino91.plume", "PlumePlugin") {
                let _ = KOTLIN.set(handle);
            }
            Ok(())
        })
        .build()
}

/// Les clés API vont dans le Keystore d'Android, chiffrées par une clé que le téléphone garde pour lui.
/// À appeler au démarrage, avant de lire la moindre clé.
pub fn use_keystore() {
    if let Ok(store) = android_native_keyring_store::Store::new() {
        keyring_core::set_default_store(store);
    }
}

/// Crée la fenêtre dans un écran de Plume : le premier ouvert (`None`) ou celui qu'Android vient d'ouvrir.
/// La page est transparente : sur l'écran ouvert depuis une autre app, l'app d'origine reste visible
/// autour de la carte. Ailleurs, l'interface peint son propre fond.
pub fn create_window(app: &AppHandle, activity_id: Option<i32>) -> tauri::Result<WebviewWindow> {
    let builder = tauri::WebviewWindowBuilder::new(app, MAIN, tauri::WebviewUrl::App("index.html".into())).transparent(true);
    match activity_id {
        Some(id) => builder.activity_id(id).build(),
        None => builder.build(),
    }
}

pub fn on_run_event(app: &AppHandle, event: RunEvent) {
    match event {
        // Le dernier écran de Plume s'est fermé : Plume reste prêt pour le prochain.
        // Sinon Tauri arrêterait tout, et le prochain écran resterait vide.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::ActivityRequested { activity_id, .. } => open_screen(app, activity_id),
        _ => {}
    }
}

/// Un nouvel écran de Plume s'ouvre (menu de sélection, Partager ou icône) : la fenêtre y passe.
fn open_screen(app: &AppHandle, activity_id: i32) {
    if let Some(state) = app.try_state::<AppState>() {
        state.cancel_job();
    }
    CAN_REPLACE.store(false, Ordering::Relaxed);
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        // Le Kotlin ferme l'ancien écran : sa fenêtre disparaît quand Android le détruit.
        let mut waited = Duration::ZERO;
        while app.get_webview_window(MAIN).is_some() && waited < OLD_SCREEN_WAIT {
            tokio::time::sleep(OLD_SCREEN_STEP).await;
            waited += OLD_SCREEN_STEP;
        }
        if create_window(&app, Some(activity_id)).is_ok() {
            // Toujours la popup, sauf sans clé : l'écran de premier lancement.
            window::show(&app, View::Popup);
        }
    });
}

/// Quitte l'écran de Plume : retour à l'app d'origine (menu de sélection, Partager) ou à l'écran
/// d'accueil du téléphone (icône).
pub fn leave(window: &WebviewWindow) {
    let Some(kotlin) = KOTLIN.get() else {
        return;
    };
    CAN_REPLACE.store(false, Ordering::Relaxed);
    let window = window.clone();
    tauri::async_runtime::spawn(async move {
        let _ = kotlin
            .run_mobile_plugin_with_webview_async::<serde_json::Value>(window.as_ref(), "leave", ())
            .await;
    });
}

#[derive(Serialize)]
struct TextArgs {
    text: String,
}

/// Copier : met le résultat dans le presse-papiers d'Android.
pub fn copy(text: &str) -> Result<(), ErrorCode> {
    let kotlin = KOTLIN.get().ok_or(ErrorCode::Clipboard)?;
    let args = TextArgs { text: text.to_string() };
    // Les commandes simples tournent sur le fil de l'interface d'Android, qui exécute aussi le Kotlin :
    // on n'attend pas sa réponse, ce serait un blocage.
    tauri::async_runtime::spawn(async move {
        let _ = kotlin.run_mobile_plugin_async::<serde_json::Value>("copy", args).await;
    });
    Ok(())
}

/// Remplacer : renvoie le résultat à l'app d'origine, qui le met à la place de la sélection, et
/// ferme l'écran de Plume. Si l'app d'origine n'attend rien (texte partagé, sélection non
/// modifiable, texte collé à la main), le résultat est seulement copié.
pub fn replace(app: &AppHandle, text: String) -> Result<(), ErrorCode> {
    let window = app.get_webview_window(MAIN);
    let (Some(kotlin), Some(window), true) = (KOTLIN.get(), window, CAN_REPLACE.load(Ordering::Relaxed)) else {
        copy(&text)?;
        return Err(ErrorCode::NoTarget);
    };
    if let Some(state) = app.try_state::<AppState>() {
        state.cancel_job();
    }
    CAN_REPLACE.store(false, Ordering::Relaxed);
    tauri::async_runtime::spawn(async move {
        let _ = kotlin
            .run_mobile_plugin_with_webview_async::<serde_json::Value>(window.as_ref(), "replace", TextArgs { text })
            .await;
    });
    Ok(())
}

/// Ce que le Kotlin renvoie : le texte reçu par l'écran, s'il y en a un.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Incoming {
    text: String,
    can_replace: bool,
    action: String,
}

/// Texte reçu d'une autre app, pour l'interface.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedText {
    text: String,
    /// Remplacer peut renvoyer le résultat à l'app d'origine. Sinon, l'interface propose seulement Copier.
    can_replace: bool,
    /// L'entrée touchée : « translate » (Traduire avec Plume), « fix » (Corriger avec Plume) ou
    /// « share » (Partager, l'onglet choisi dans les réglages).
    action: &'static str,
}

/// Le texte reçu par cet écran (menu de sélection ou Partager), une seule fois. Rien si l'écran
/// vient de l'icône de Plume.
#[tauri::command]
pub async fn take_shared_text(window: WebviewWindow) -> Option<SharedText> {
    let kotlin = KOTLIN.get()?;
    let incoming = kotlin
        .run_mobile_plugin_with_webview_async::<Incoming>(window.as_ref(), "takeSharedText", ())
        .await
        .unwrap_or_default();
    if incoming.text.is_empty() {
        return None;
    }
    CAN_REPLACE.store(incoming.can_replace, Ordering::Relaxed);
    let action = match incoming.action.as_str() {
        "translate" => "translate",
        "fix" => "fix",
        _ => "share",
    };
    Some(SharedText { text: incoming.text, can_replace: incoming.can_replace, action })
}

#[derive(Serialize)]
struct ColorArgs {
    color: Option<String>,
}

/// Couleur des bandes derrière les barres d'Android (heure, navigation), que la page ne couvre pas :
/// le voile autour de la carte, ou le fond de Plume en plein écran. `None` : transparent.
#[tauri::command]
pub async fn paint_screen(window: WebviewWindow, color: Option<String>) {
    let Some(kotlin) = KOTLIN.get() else {
        return;
    };
    let _ = kotlin
        .run_mobile_plugin_with_webview_async::<serde_json::Value>(window.as_ref(), "paint", ColorArgs { color })
        .await;
}

/// Partager : ouvre le menu Partager d'Android avec le résultat (messagerie, mail, notes…).
#[tauri::command]
pub async fn share_result(window: WebviewWindow, text: String) -> Result<(), ErrorCode> {
    let kotlin = KOTLIN.get().ok_or(ErrorCode::Unknown)?;
    kotlin
        .run_mobile_plugin_with_webview_async::<serde_json::Value>(window.as_ref(), "share", TextArgs { text })
        .await
        .map(|_| ())
        .map_err(|_| ErrorCode::Unknown)
}

/// Pas de zone de notification sur Android.
pub mod tray {
    use tauri::AppHandle;

    pub fn create(_app: &AppHandle) -> tauri::Result<()> {
        Ok(())
    }

    pub fn refresh(_app: &AppHandle) {}
}

/// Pas de raccourci de secours sur Android : on sélectionne un texte, puis on touche « Plume ».
pub mod shortcut {
    use tauri::AppHandle;

    pub fn register(_app: &AppHandle, _shortcut: &str) -> bool {
        false
    }
}

/// Plume ne se lance pas au démarrage du téléphone (l'option n'est pas proposée). Même forme que
/// le plugin de démarrage de Tauri, pour que `commands.rs` reste le même partout.
pub trait AutostartExt {
    fn autolaunch(&self) -> NoAutostart;
}

impl AutostartExt for AppHandle {
    fn autolaunch(&self) -> NoAutostart {
        NoAutostart
    }
}

pub struct NoAutostart;

impl NoAutostart {
    pub fn is_enabled(&self) -> Result<bool, ErrorCode> {
        Ok(false)
    }

    pub fn enable(&self) -> Result<(), ErrorCode> {
        Err(ErrorCode::Unknown)
    }

    pub fn disable(&self) -> Result<(), ErrorCode> {
        Ok(())
    }
}
