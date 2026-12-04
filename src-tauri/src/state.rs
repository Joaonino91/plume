use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex, MutexGuard, PoisonError,
    },
    time::{Duration, Instant, SystemTime},
};

use crate::{i18n, secrets::KeyStatus, settings::Settings, window::View};

/// État partagé de Plume, accessible depuis les commandes et la zone de notification.
/// Il ne contient jamais de clé API, seulement les 4 derniers caractères de celles qui sont enregistrées.
pub struct AppState {
    settings: Mutex<Settings>,
    /// IA → 4 derniers caractères de sa clé, pour les IA qui ont une clé enregistrée.
    keys: Mutex<BTreeMap<String, String>>,
    view: Mutex<View>,
    paused: AtomicBool,
    /// En développement, on ne touche pas au démarrage de Windows : on retient juste le choix.
    dev_autostart: AtomicBool,
    /// Fenêtre d'où vient le texte capturé, pour y recoller le résultat (Remplacer).
    source_window: Mutex<Option<isize>>,
    /// Moment où la fenêtre a été affichée, pour ne pas la masquer sur une perte de focus parasite.
    shown_at: Mutex<Option<Instant>>,
    /// Demande à l'IA en cours (son numéro et sa tâche), pour pouvoir l'annuler.
    job: Mutex<Option<(u64, tauri::async_runtime::JoinHandle<()>)>>,
    /// Style de fenêtre choisi au démarrage (« native » ou « rounded »).
    window_style: String,
    /// Nouvelle version de Plume trouvée sur GitHub (« 1.2.0 »), s'il y en a une (update.rs).
    update: Mutex<Option<String>>,
    /// Moment de la dernière recherche de mise à jour réussie. L'heure du PC, pas un chronomètre :
    /// elle continue d'avancer pendant la veille.
    update_checked: Mutex<Option<SystemTime>>,
    pub http: reqwest::Client,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl AppState {
    pub fn new(settings: Settings, keys: BTreeMap<String, String>) -> Self {
        Self {
            window_style: settings.window_style.clone(),
            job: Mutex::new(None),
            settings: Mutex::new(settings),
            keys: Mutex::new(keys),
            view: Mutex::new(View::Popup),
            paused: AtomicBool::new(false),
            dev_autostart: AtomicBool::new(false),
            source_window: Mutex::new(None),
            shown_at: Mutex::new(None),
            update: Mutex::new(None),
            update_checked: Mutex::new(None),
            http: crate::ai::http_client(),
        }
    }

    pub fn settings(&self) -> Settings {
        lock(&self.settings).clone()
    }

    pub fn set_settings(&self, settings: Settings) {
        *lock(&self.settings) = settings;
    }

    /// Langue de l'interface réellement utilisée (le réglage « Automatique » est résolu).
    pub fn ui_lang(&self) -> String {
        i18n::resolve(&lock(&self.settings).ui_language)
    }

    /// La clé de l'IA choisie est-elle enregistrée ?
    pub fn key_status(&self) -> KeyStatus {
        let provider = lock(&self.settings).provider.clone();
        let last4 = lock(&self.keys).get(&provider).cloned();
        KeyStatus { saved: last4.is_some(), last4 }
    }

    pub fn saved_keys(&self) -> BTreeMap<String, String> {
        lock(&self.keys).clone()
    }

    pub fn has_key_for(&self, provider: &str) -> bool {
        lock(&self.keys).contains_key(provider)
    }

    /// Note qu'une clé a été enregistrée (`Some` : ses 4 derniers caractères) ou supprimée (`None`).
    pub fn set_key(&self, provider: &str, last4: Option<String>) {
        let mut keys = lock(&self.keys);
        match last4 {
            Some(last4) => keys.insert(provider.to_string(), last4),
            None => keys.remove(provider),
        };
    }

    pub fn view(&self) -> View {
        *lock(&self.view)
    }

    pub fn set_view(&self, view: View) {
        *lock(&self.view) = view;
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    /// Met la détection en pause ou la relance (le hook clavier suit).
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::Relaxed);
        crate::hotkey::set_paused(paused);
    }

    pub fn source_window(&self) -> Option<isize> {
        *lock(&self.source_window)
    }

    pub fn set_source_window(&self, hwnd: Option<isize>) {
        *lock(&self.source_window) = hwnd;
    }

    pub fn mark_shown(&self) {
        *lock(&self.shown_at) = Some(Instant::now());
    }

    /// La fenêtre vient-elle d'être affichée (moins de `within`) ?
    pub fn shown_recently(&self, within: Duration) -> bool {
        lock(&self.shown_at).is_some_and(|at| at.elapsed() < within)
    }

    pub fn window_style(&self) -> &str {
        &self.window_style
    }

    /// Retient la nouvelle demande à l'IA et annule la précédente.
    pub fn start_job(&self, id: u64, handle: tauri::async_runtime::JoinHandle<()>) {
        if let Some((_, previous)) = lock(&self.job).replace((id, handle)) {
            previous.abort();
        }
    }

    /// Annule la demande en cours (relance, popup masquée…). Rien n'est payé pour la suite de la réponse.
    pub fn cancel_job(&self) {
        if let Some((_, job)) = lock(&self.job).take() {
            job.abort();
        }
    }

    /// Oublie une demande terminée, si c'est bien la demande en cours.
    pub fn finish_job(&self, id: u64) {
        let mut job = lock(&self.job);
        if job.as_ref().is_some_and(|(current, _)| *current == id) {
            *job = None;
        }
    }

    /// Nouvelle version à signaler. Rien si l'utilisateur ne veut pas être prévenu.
    pub fn update(&self) -> Option<String> {
        if !lock(&self.settings).check_updates {
            return None;
        }
        lock(&self.update).clone()
    }

    /// Retient la nouvelle version trouvée (ou aucune). Renvoie vrai si ça change quelque chose.
    pub fn set_update(&self, version: Option<String>) -> bool {
        let mut update = lock(&self.update);
        let changed = *update != version;
        *update = version;
        changed
    }

    pub fn mark_update_checked(&self) {
        *lock(&self.update_checked) = Some(SystemTime::now());
    }

    /// Faut-il chercher une mise à jour ? Oui si aucune recherche n'a réussi depuis `every`.
    pub fn update_check_due(&self, every: Duration) -> bool {
        lock(&self.update_checked).is_none_or(|at| at.elapsed().map_or(true, |elapsed| elapsed >= every))
    }

    pub fn dev_autostart(&self) -> bool {
        self.dev_autostart.load(Ordering::Relaxed)
    }

    pub fn set_dev_autostart(&self, enabled: bool) {
        self.dev_autostart.store(enabled, Ordering::Relaxed);
    }
}
