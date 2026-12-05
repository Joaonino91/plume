//! Commandes appelées par l'interface.
//! Aucune ne renvoie de clé API : seulement « une clé est enregistrée » et ses 4 derniers caractères.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};
#[cfg(desktop)]
use tauri_plugin_autostart::ManagerExt;
// Android : un lanceur qui ne fait rien, Plume ne se lance pas au démarrage du téléphone.
#[cfg(target_os = "android")]
use crate::android::AutostartExt as ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::{
    ai, i18n, language,
    error::ErrorCode,
    paste_back,
    prompts::{self, Task},
    providers::{self, Provider, ProviderInfo},
    secrets::{self, KeyStatus},
    settings::{self, Settings, REWRITE_MODES, TRANSLATE_TARGETS},
    state::AppState,
    tray, update,
    window::{self, View, MAIN},
};

/// Longueur maximale de la consigne libre (« Ou dis-moi quoi faire… »).
const MAX_INSTRUCTION_CHARS: usize = 500;

/// Tout ce dont l'interface a besoin pour s'afficher.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    settings: Settings,
    ui_lang: String,
    /// La clé de l'IA choisie.
    key: KeyStatus,
    /// IA → 4 derniers caractères, pour chaque clé enregistrée.
    saved_keys: BTreeMap<String, String>,
    /// Les IA proposées, dans l'ordre du menu.
    providers: Vec<ProviderInfo>,
    /// Style de la fenêtre actuelle (celui du démarrage ; un changement s'applique au prochain).
    window_style_active: String,
    autostart: bool,
    paused: bool,
    view: View,
    version: String,
    /// Nouvelle version de Plume trouvée sur GitHub (« 1.2.0 »), sinon rien.
    update: Option<String>,
}

fn autostart_enabled(app: &AppHandle, state: &AppState) -> bool {
    if cfg!(debug_assertions) {
        state.dev_autostart()
    } else {
        app.autolaunch().is_enabled().unwrap_or(false)
    }
}

fn snapshot(app: &AppHandle, state: &AppState) -> AppSnapshot {
    AppSnapshot {
        settings: state.settings(),
        ui_lang: state.ui_lang(),
        key: state.key_status(),
        saved_keys: state.saved_keys(),
        providers: providers::infos(),
        window_style_active: state.window_style().to_string(),
        autostart: autostart_enabled(app, state),
        paused: state.is_paused(),
        view: state.view(),
        version: app.package_info().version.to_string(),
        update: state.update(),
    }
}

fn provider(id: &str) -> Result<&'static Provider, ErrorCode> {
    providers::get(id).ok_or(ErrorCode::Unknown)
}

/// Fait d'une IA l'IA utilisée et enregistre ce choix.
fn use_provider(app: &AppHandle, state: &AppState, id: &str) -> Result<(), ErrorCode> {
    let mut settings = state.settings();
    if settings.provider != id {
        settings.provider = id.to_string();
        settings::save(app, &settings).map_err(|_| ErrorCode::Settings)?;
        state.set_settings(settings);
    }
    Ok(())
}

#[tauri::command]
pub fn get_app_state(app: AppHandle, state: State<'_, AppState>) -> AppSnapshot {
    snapshot(&app, &state)
}

#[tauri::command]
pub fn save_settings(app: AppHandle, state: State<'_, AppState>, settings: Settings) -> Result<AppSnapshot, ErrorCode> {
    let previous = state.settings();
    let previous_lang = state.ui_lang();
    let mut settings = settings.sanitized();
    // On ne passe à une autre IA que si sa clé est enregistrée (voir save_api_key et set_provider).
    if settings.provider != previous.provider && !state.has_key_for(&settings.provider) {
        settings.provider = previous.provider;
    }
    settings::save(&app, &settings).map_err(|_| ErrorCode::Settings)?;
    crate::hotkey::set_delay_ms(settings.double_copy_delay_ms);
    let shortcut_changed = settings.fallback_shortcut != previous.fallback_shortcut;
    let shortcut = settings.fallback_shortcut.clone();
    let check_updates = settings.check_updates;
    state.set_settings(settings);
    if shortcut_changed {
        crate::shortcut::register(&app, &shortcut);
    }
    if check_updates != previous.check_updates {
        // Coupé : la nouvelle version n'est plus signalée. Rallumé : on cherche tout de suite.
        update::notify(&app);
        if check_updates {
            update::check_soon(&app);
        }
    } else if state.ui_lang() != previous_lang {
        tray::refresh(&app);
    }
    Ok(snapshot(&app, &state))
}

/// L'interface dit quelle vue elle affiche (pour « masquer quand je clique ailleurs », réservé à la popup).
#[tauri::command]
pub fn set_view(state: State<'_, AppState>, view: View) {
    let view = if state.key_status().saved { view } else { View::Onboarding };
    state.set_view(view);
}

/// Teste la clé d'une IA avec un appel gratuit, l'enregistre dans le coffre-fort du système,
/// puis fait de cette IA l'IA utilisée.
#[tauri::command]
pub async fn save_api_key(
    app: AppHandle,
    state: State<'_, AppState>,
    provider_id: String,
    key: String,
) -> Result<AppSnapshot, ErrorCode> {
    let provider = provider(&provider_id)?;
    let key = secrets::normalize(&key)?;
    ai::check_key(&state.http, provider, &key).await?;
    secrets::save(provider.id, &key).map_err(|_| ErrorCode::Keychain)?;
    state.set_key(provider.id, Some(secrets::last4(&key)));
    use_provider(&app, &state, provider.id)?;
    tray::refresh(&app);
    Ok(snapshot(&app, &state))
}

/// Passe à une autre IA dont la clé est déjà enregistrée.
#[tauri::command]
pub fn set_provider(app: AppHandle, state: State<'_, AppState>, provider_id: String) -> Result<AppSnapshot, ErrorCode> {
    let provider = provider(&provider_id)?;
    if !state.has_key_for(provider.id) {
        return Err(ErrorCode::EmptyKey);
    }
    use_provider(&app, &state, provider.id)?;
    Ok(snapshot(&app, &state))
}

/// Teste la clé de l'IA utilisée, sans jamais la renvoyer.
#[tauri::command]
pub async fn test_api_key(state: State<'_, AppState>) -> Result<(), ErrorCode> {
    let provider = provider(&state.settings().provider)?;
    let key = secrets::load(provider.id).ok_or(ErrorCode::InvalidKey)?;
    ai::check_key(&state.http, provider, &key).await
}

/// Supprime la clé de l'IA utilisée. Sans clé, Plume revient à l'écran de premier lancement.
#[tauri::command]
pub fn delete_api_key(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, ErrorCode> {
    let provider_id = state.settings().provider;
    secrets::delete(&provider_id).map_err(|_| ErrorCode::Keychain)?;
    state.set_key(&provider_id, None);
    state.set_paused(false);
    state.set_view(View::Onboarding);
    tray::refresh(&app);
    Ok(snapshot(&app, &state))
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<bool, ErrorCode> {
    if cfg!(debug_assertions) {
        // En développement, l'exe de test ne marche pas sans le serveur de dev :
        // on ne l'inscrit pas au démarrage de Windows, on retient juste le choix.
        state.set_dev_autostart(enabled);
        return Ok(enabled);
    }
    let launcher = app.autolaunch();
    if launcher.is_enabled().unwrap_or(false) != enabled {
        let result = if enabled { launcher.enable() } else { launcher.disable() };
        result.map_err(|_| ErrorCode::Unknown)?;
    }
    Ok(launcher.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub fn finish_onboarding(app: AppHandle, state: State<'_, AppState>) -> Result<AppSnapshot, ErrorCode> {
    let mut settings = state.settings();
    settings.onboarding_done = true;
    // Une nouvelle installation n'a pas besoin de « Quoi de neuf » : il viendra à la prochaine version.
    settings.last_seen_version = app.package_info().version.to_string();
    settings::save(&app, &settings).map_err(|_| ErrorCode::Settings)?;
    state.set_settings(settings);
    state.set_view(View::Popup);
    // Android : pas de zone de notification où se cacher, l'interface passe à la popup.
    #[cfg(desktop)]
    window::hide(&app);
    Ok(snapshot(&app, &state))
}

/// Ouvre dans le navigateur la page où l'on crée une clé chez le fournisseur de l'IA.
/// Les adresses sont fixes (providers.rs) : l'interface ne peut pas faire ouvrir n'importe quel lien.
#[tauri::command]
pub fn open_key_page(app: AppHandle, provider_id: String) -> Result<(), ErrorCode> {
    let provider = provider(&provider_id)?;
    app.opener()
        .open_url(provider.key_url, None::<&str>)
        .map_err(|_| ErrorCode::Unknown)
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    window::hide(&app);
}

/// Copier : met le résultat dans le presse-papiers.
#[tauri::command]
pub fn copy_result(text: String) -> Result<(), ErrorCode> {
    paste_back::copy(&text)
}

/// Remplacer : cache Plume et recolle le résultat dans l'app d'où vient le texte.
/// `Elevated` ou `NoTarget` : impossible de recoller, mais le résultat a été copié.
#[tauri::command]
pub fn replace_result(app: AppHandle, state: State<'_, AppState>, text: String) -> Result<(), ErrorCode> {
    paste_back::replace(&app, &state, text)
}

/// Les autorisations de macOS (toujours accordées ailleurs : Windows ne demande rien de tel).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MacPermissions {
    /// « Surveillance de l'entrée », pour ⌘ + C + C.
    input: bool,
    /// « Accessibilité », pour Remplacer et le raccourci de secours.
    accessibility: bool,
}

#[tauri::command]
pub fn mac_permissions() -> MacPermissions {
    #[cfg(target_os = "macos")]
    let permissions = MacPermissions {
        input: crate::hotkey::macos::input_monitoring_granted(),
        accessibility: crate::hotkey::macos::accessibility_granted(),
    };
    #[cfg(not(target_os = "macos"))]
    let permissions = MacPermissions { input: true, accessibility: true };
    permissions
}

/// Bouton « Autoriser » : macOS ajoute Plume à la liste, puis Plume ouvre la bonne page de Réglages Système.
/// `kind` : « input » ou « accessibility ».
#[tauri::command]
pub fn allow_mac_permission(kind: String) {
    #[cfg(target_os = "macos")]
    {
        crate::hotkey::macos::ask_permission(&kind);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = kind;
}

/// Redémarre Plume, par exemple pour appliquer un nouveau style de fenêtre. Plume rouvre ensuite ses réglages.
/// Tauri libère d'abord le verrou « une seule instance », pour que la nouvelle instance ne soit pas refusée.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    window::hide(&app);
    // La nouvelle instance hérite de cette variable (lib.rs) : elle rouvre les réglages,
    // même si Plume avait été lancé avec Windows.
    std::env::set_var(crate::RESTART_ENV, "1");
    app.request_restart();
}

/// Ce que l'interface demande : traduire ou réécrire un texte.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiRequest {
    /// Numéro choisi par l'interface, renvoyé dans chaque événement pour ignorer les réponses périmées.
    id: u64,
    /// « translate » ou « rewrite ».
    tab: String,
    /// Langue cible (« auto » ou un code de `TRANSLATE_TARGETS`).
    target: String,
    /// Mode de réécriture (`REWRITE_MODES`), ou « custom » avec `instruction`.
    mode: String,
    instruction: Option<String>,
    text: String,
}

/// Événement envoyé à l'interface pendant une demande : un morceau, la fin ou une erreur.
/// `text` est toujours le texte complet reçu jusque-là, déjà nettoyé.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AiEvent {
    id: u64,
    kind: &'static str,
    text: Option<String>,
    error: Option<ErrorCode>,
    /// Traduire en Auto : la langue choisie par Plume, que l'interface affiche à côté de « Auto ».
    auto_target: Option<&'static str>,
}

fn emit_ai(app: &AppHandle, event: AiEvent) {
    let _ = app.emit_to(MAIN, "plume://ai", event);
}

/// Lance une traduction ou une réécriture. La réponse arrive par des événements `plume://ai`.
/// Toute demande précédente encore en cours est annulée.
#[tauri::command]
pub fn run_ai(app: AppHandle, state: State<'_, AppState>, request: AiRequest) -> Result<(), ErrorCode> {
    let text = request.text;
    if text.trim().is_empty() {
        state.cancel_job();
        return Ok(());
    }
    if text.chars().count() > ai::MAX_TEXT_CHARS {
        return Err(ErrorCode::TooLong);
    }
    let settings = state.settings();
    let provider = provider(&settings.provider)?;
    let key = secrets::load(provider.id).ok_or(ErrorCode::InvalidKey)?;

    let translate = request.tab == "translate";
    let target: &'static str = TRANSLATE_TARGETS.iter().copied().find(|&t| t == request.target).unwrap_or("auto");
    let instruction: Option<String> = request
        .instruction
        .map(|i| i.trim().chars().take(MAX_INSTRUCTION_CHARS).collect::<String>())
        .filter(|i| !i.is_empty());
    let mode: &'static str = if request.mode == "custom" && instruction.is_some() {
        "custom"
    } else {
        REWRITE_MODES.iter().copied().find(|&m| m == request.mode).unwrap_or("fix")
    };
    // Règles perso : celles de l'utilisateur, sinon le texte par défaut dans la langue de l'interface.
    let ui_lang = state.ui_lang();
    let rules = settings.rules.clone().unwrap_or_else(|| i18n::t(&ui_lang, "settings.rules.default"));
    // Auto traduit vers la langue de l'utilisateur (language.rs).
    let home = language::home_language(&ui_lang);

    let models = settings.models_for(provider.id);
    // La petite question « quelle langue ? » part toujours vers le modèle Rapide.
    let name_model = models.fast.clone();
    let (model, effort) = match settings.model_tier.as_str() {
        "fast" => (models.fast, "low"),
        "max" => (models.max, "medium"),
        _ => (models.balanced, "low"),
    };
    let max_tokens = ai::max_tokens_for(&text);

    let id = request.id;
    let strip = settings.strip_em_dashes;
    let http = state.http.clone();
    let task_app = app.clone();
    let handle = tauri::async_runtime::spawn(async move {
        let (prompt, auto_target) = if translate {
            let prepared = language::prepare_translation(&http, provider, &key, name_model, &text, target, home).await;
            let task = Task::Translate { target: prepared.target, source: prepared.source.as_deref() };
            (prompts::build(task, &text, &rules), (target == "auto").then_some(prepared.target))
        } else {
            let task = Task::Rewrite { mode, instruction: instruction.as_deref(), lang: language::detect(&text) };
            (prompts::build(task, &text, &rules), None)
        };
        let req = ai::Request { system: prompt.system, user: prompt.user, model, max_tokens, effort };
        let mut raw = String::new();
        let result = ai::stream(&http, provider, &key, &req, |chunk| {
            raw.push_str(chunk);
            let text = Some(prompts::clean_output(&raw, strip));
            emit_ai(&task_app, AiEvent { id, kind: "chunk", text, error: None, auto_target });
        })
        .await;
        let text = Some(prompts::clean_output(&raw, strip));
        let event = match result {
            Ok(()) => AiEvent { id, kind: "done", text, error: None, auto_target },
            Err(code) => AiEvent { id, kind: "error", text, error: Some(code), auto_target },
        };
        emit_ai(&task_app, event);
        if let Some(state) = task_app.try_state::<AppState>() {
            state.finish_job(id);
        }
    });
    state.start_job(id, handle);
    Ok(())
}

/// Annule la demande en cours.
#[tauri::command]
pub fn cancel_ai(state: State<'_, AppState>) {
    state.cancel_job();
}

/// « Vérifier maintenant » dans les réglages : demande à GitHub le numéro de la dernière version.
/// Renvoie la nouvelle version, ou rien si Plume est à jour.
#[tauri::command]
pub async fn check_updates(app: AppHandle) -> Result<Option<String>, ErrorCode> {
    update::check(&app).await
}

/// Ouvre dans le navigateur la page de la dernière version de Plume (adresse fixe, update.rs).
#[tauri::command]
pub fn open_update_page(app: AppHandle) -> Result<(), ErrorCode> {
    update::open_page(&app)
}
