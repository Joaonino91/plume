//! Cœur de Plume : zone de notification, fenêtre, détection de Ctrl + C + C, réglages, clés API
//! et appels aux IA. Tout ce qui touche au système et aux clés API vit ici, jamais dans l'interface web.

mod ai;
#[cfg(target_os = "android")]
mod android;
#[cfg(desktop)]
mod capture;
mod commands;
mod error;
#[cfg(test)]
mod essai_ia;
#[cfg(desktop)]
mod exceptions;
mod hotkey;
mod i18n;
mod language;
mod paste_back;
mod prompts;
mod providers;
mod secrets;
mod settings;
#[cfg(desktop)]
mod shortcut;
mod sse;
mod state;
#[cfg(desktop)]
mod tray;
mod update;
mod window;

// Android : ni zone de notification ni raccourci de secours, ces deux modules n'y font rien.
#[cfg(target_os = "android")]
use android::{shortcut, tray};

use std::time::Duration;

use tauri::Manager;
#[cfg(desktop)]
use tauri_plugin_global_shortcut::ShortcutState;

use crate::state::AppState;
use crate::window::View;

/// Argument ajouté quand Windows lance Plume à l'ouverture de session.
pub const AUTOSTART_FLAG: &str = "--autostart";

/// Variable d'environnement posée par le bouton « Redémarrer Plume » (commands::restart_app) :
/// la nouvelle instance en hérite et rouvre les réglages.
pub const RESTART_ENV: &str = "PLUME_RESTARTED";

/// Une perte de focus juste après l'ouverture vient de Windows, pas de l'utilisateur : on l'ignore.
const BLUR_GRACE: Duration = Duration::from_millis(400);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // Sur ordinateur seulement : une seule instance, démarrage avec le système, raccourci de secours.
    #[cfg(desktop)]
    let builder = builder
        // Doit rester le premier plugin : relancer l'exe ouvre simplement la popup de l'instance déjà lancée.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            window::show(app, View::Popup);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_FLAG]),
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        let app = app.clone();
                        std::thread::spawn(move || capture::on_fallback_shortcut(&app));
                    }
                })
                .build(),
        );
    // Android : le menu de sélection, Partager, le presse-papiers et le retour du texte (android.rs).
    #[cfg(target_os = "android")]
    let builder = builder.plugin(android::init());
    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Sur Mac, Plume vit dans la barre des menus, sans icône dans le Dock (voir aussi Info.plist).
            #[cfg(target_os = "macos")]
            {
                app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            }
            // Android : les clés vont dans le Keystore. À choisir avant de lire la moindre clé.
            #[cfg(target_os = "android")]
            android::use_keystore();

            let handle = app.handle();
            let settings = settings::load(handle);
            hotkey::set_delay_ms(settings.double_copy_delay_ms);
            let fallback = settings.fallback_shortcut.clone();
            let rounded = settings.window_style == "rounded";
            app.manage(AppState::new(settings, secrets::saved_keys()));

            // Si Plume est inscrit au démarrage de Windows, l'inscription suit l'exe ouvert en dernier.
            // Sinon une vieille copie (par exemple dans Téléchargements) continuerait d'être lancée.
            // `is_enabled` est faux si l'utilisateur a désactivé Plume dans le Gestionnaire des tâches :
            // ce choix-là est respecté.
            #[cfg(all(desktop, not(debug_assertions)))]
            {
                use tauri_plugin_autostart::ManagerExt;
                let launcher = handle.autolaunch();
                if launcher.is_enabled().unwrap_or(false) {
                    let _ = launcher.enable();
                }
            }

            window::create(handle, rounded)?;
            tray::create(handle)?;

            // Ctrl + C + C : hook clavier sur son propre fil d'exécution.
            #[cfg(windows)]
            {
                let app_for_hook = handle.clone();
                hotkey::windows::start(move |trigger| capture::on_double_copy(&app_for_hook, trigger));
            }
            // ⌘ + C + C : écoute du clavier en lecture seule, dès que macOS l'autorise.
            #[cfg(target_os = "macos")]
            {
                let app_for_hook = handle.clone();
                hotkey::macos::start(move |trigger| capture::on_double_copy(&app_for_hook, trigger));
            }
            shortcut::register(handle, &fallback);
            // Nouvelle version sur GitHub ? Une minute après le démarrage, puis une fois par jour au plus.
            update::start(handle);

            let at_login = std::env::args().any(|arg| arg == AUTOSTART_FLAG);
            let restarted = std::env::var_os(RESTART_ENV).is_some();
            if restarted {
                std::env::remove_var(RESTART_ENV);
            }
            let has_key = app.state::<AppState>().key_status().saved;
            // Mac : une autorisation manque. macOS vient de quitter et rouvrir Plume après
            // « Surveillance de l'entrée », ou une nouvelle version les a perdues. Plume rouvre
            // ses réglages, où elles sont en haut, pour donner l'autre.
            #[cfg(target_os = "macos")]
            let missing_permission =
                !(hotkey::macos::input_monitoring_granted() && hotkey::macos::accessibility_granted());
            #[cfg(not(target_os = "macos"))]
            let missing_permission = false;
            if !has_key {
                // Sans clé valide, l'écran de premier lancement s'affiche et rien d'autre n'est accessible.
                window::show(handle, View::Onboarding);
            } else if restarted || (missing_permission && !at_login) {
                // Redémarrage depuis les réglages (nouveau style), ou autorisation de macOS à donner.
                window::show(handle, View::Settings);
            } else if !at_login {
                window::show(handle, View::Popup);
            }
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // La croix ou Alt + F4 cachent Plume dans la zone de notification au lieu de le quitter.
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                window::hide(window.app_handle());
            }
            // « Masquer Plume quand je clique ailleurs » : seulement pour la popup, et pas sur Android,
            // où l'écran de Plume perd le focus dès qu'on ouvre le volet des notifications.
            tauri::WindowEvent::Focused(false) if cfg!(desktop) => {
                if let Some(state) = window.app_handle().try_state::<AppState>() {
                    if state.view() == View::Popup && state.settings().hide_on_blur && !state.shown_recently(BLUR_GRACE) {
                        window::hide(window.app_handle());
                    }
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_state,
            commands::save_settings,
            commands::save_api_key,
            commands::set_provider,
            commands::test_api_key,
            commands::delete_api_key,
            commands::set_autostart,
            commands::finish_onboarding,
            commands::open_key_page,
            commands::hide_window,
            commands::copy_result,
            commands::replace_result,
            commands::restart_app,
            commands::set_view,
            commands::run_ai,
            commands::cancel_ai,
            commands::check_updates,
            commands::open_update_page,
            commands::mac_permissions,
            commands::allow_mac_permission,
            #[cfg(target_os = "android")]
            android::take_shared_text,
            #[cfg(target_os = "android")]
            android::share_result,
            #[cfg(target_os = "android")]
            android::paint_screen,
        ])
        .build(tauri::generate_context!())
        .expect("Plume n'a pas pu démarrer")
        .run(|_app, _event| {
            // Android : un nouvel écran de Plume (menu de sélection, Partager, icône) reçoit la fenêtre.
            #[cfg(target_os = "android")]
            android::on_run_event(_app, _event);
        });
}
