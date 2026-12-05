//! Réglages de Plume, enregistrés en JSON dans le dossier de config de l'utilisateur
//! (le dossier standard de Tauri : `%APPDATA%\io.github.joaonino91.plume\settings.json` sous Windows).
//! Les clés API n'y sont jamais : elles restent dans le coffre-fort du système (voir secrets.rs).

use std::{collections::BTreeMap, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::{i18n, providers};

pub const MIN_DOUBLE_COPY_MS: u32 = 300;
pub const MAX_DOUBLE_COPY_MS: u32 = 800;
pub const MIN_AUTO_RUN_LIMIT: u32 = 100;
pub const MAX_AUTO_RUN_LIMIT: u32 = 100_000;
pub const MAX_RULES_CHARS: usize = 4_000;
pub const MAX_MODEL_ID_CHARS: usize = 100;
/// Version du fichier de réglages. 2 : « masquer quand je clique ailleurs » décoché par défaut.
pub const SETTINGS_VERSION: u32 = 2;

const THEMES: &[&str] = &["system", "light", "dark"];
/// Style de la fenêtre : coins et ombre de Windows 11, ou fenêtre transparente aux coins de 16 px.
const WINDOW_STYLES: &[&str] = &["native", "rounded"];
/// Le jaune, couleur de Plume, reste le premier et celui par défaut (même liste que dans api.ts).
const ACCENTS: &[&str] = &["yellow", "green", "teal", "blue", "purple", "pink"];
/// Fond de la fenêtre : uni (par défaut) ou un dégradé, en version claire et sombre (même liste que dans api.ts).
const BACKDROPS: &[&str] = &["plain", "honey", "dawn", "lagoon", "mint", "lavender"];
const MODEL_TIERS: &[&str] = &["fast", "balanced", "max"];
const TABS: &[&str] = &["translate", "rewrite"];
/// Onglet ouvert par Ctrl + C + C : toujours Traduire, toujours Réécrire, ou le dernier utilisé.
const OPEN_TABS: &[&str] = &["translate", "rewrite", "last"];
/// Langues cibles de la traduction, « auto » = FR ⇄ EN.
pub const TRANSLATE_TARGETS: &[&str] = &[
    "auto", "fr", "en", "es", "pt", "it", "de", "nl", "id", "ms", "zh", "ja", "ko", "ar",
];
/// Modes de réécriture.
pub const REWRITE_MODES: &[&str] = &["fix", "improve", "pro", "casual", "shorter"];

/// Identifiants des modèles pour Rapide, Équilibré et Max.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Models {
    pub fast: String,
    pub balanced: String,
    pub max: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Version du fichier, pour adapter un fichier écrit par une version plus ancienne de Plume.
    /// Absente des fichiers les plus anciens : elle vaut alors 0.
    #[serde(default)]
    pub settings_version: u32,
    /// « auto » ou un code de langue de `src/i18n/languages.json`.
    pub ui_language: String,
    pub theme: String,
    pub accent: String,
    /// Fond de la fenêtre (`BACKDROPS`).
    pub backdrop: String,
    /// Appliqué au prochain démarrage de Plume (la fenêtre est créée au lancement).
    pub window_style: String,
    /// IA choisie (identifiant de `providers.rs`).
    pub provider: String,
    pub model_tier: String,
    /// Modèles modifiés à la main, par IA. Une IA absente utilise ses modèles par défaut.
    pub provider_models: BTreeMap<String, Models>,
    /// `None` : règles par défaut, qui suivent la langue de l'interface.
    /// `Some` : texte modifié par l'utilisateur, gardé tel quel.
    pub rules: Option<String>,
    pub auto_run: bool,
    pub auto_run_limit: u32,
    pub hide_on_blur: bool,
    pub strip_em_dashes: bool,
    pub restore_clipboard: bool,
    pub double_copy_delay_ms: u32,
    pub fallback_shortcut: String,
    /// Onglet ouvert par Ctrl + C + C (`OPEN_TABS`).
    pub open_tab: String,
    pub last_tab: String,
    pub translate_target: String,
    pub rewrite_mode: String,
    pub show_changes: bool,
    pub onboarding_done: bool,
    /// Chercher une fois par jour si une nouvelle version est publiée sur GitHub (update.rs).
    /// Absent des fichiers écrits avant la 1.1.0 : activé, comme pour une nouvelle installation.
    pub check_updates: bool,
    /// Nouvelle version dont l'utilisateur a masqué le bandeau dans la popup (vide : aucune).
    /// Le bandeau revient pour la version suivante.
    pub update_dismissed: String,
    /// Dernière version de Plume dont l'utilisateur a vu « Quoi de neuf ». Vide : jamais vu, ou réglages
    /// écrits avant la 1.2.0. Après le premier lancement, elle prend la version installée.
    pub last_seen_version: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            settings_version: SETTINGS_VERSION,
            ui_language: "auto".into(),
            theme: "system".into(),
            accent: "yellow".into(),
            backdrop: "plain".into(),
            window_style: "native".into(),
            provider: providers::DEFAULT.into(),
            model_tier: "balanced".into(),
            provider_models: BTreeMap::new(),
            rules: None,
            auto_run: true,
            auto_run_limit: 5_000,
            // Décoché : une popup qui disparaît au moindre clic est pénible.
            hide_on_blur: false,
            strip_em_dashes: true,
            restore_clipboard: false,
            double_copy_delay_ms: 500,
            fallback_shortcut: "Alt+Shift+T".into(),
            // Ctrl + C + C ouvre la traduction par défaut.
            open_tab: "translate".into(),
            last_tab: "translate".into(),
            translate_target: "auto".into(),
            rewrite_mode: "fix".into(),
            show_changes: true,
            onboarding_done: false,
            check_updates: true,
            update_dismissed: String::new(),
            last_seen_version: String::new(),
        }
    }
}

fn keep_if_allowed(value: &mut String, allowed: &[&str], default: &str) {
    if !allowed.contains(&value.as_str()) {
        *value = default.to_string();
    }
}

/// Un numéro de version (« 1.2.0 ») ou rien : tout le reste est effacé.
fn clean_version(value: &mut String) {
    let valid = value.len() <= 20 && value.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !valid {
        value.clear();
    }
}

fn clean_model_id(value: &mut String, default: &str) {
    let trimmed = value.trim();
    *value = if trimmed.is_empty() || trimmed.chars().count() > MAX_MODEL_ID_CHARS {
        default.to_string()
    } else {
        trimmed.to_string()
    };
}

impl Settings {
    /// Modèles à utiliser pour une IA : ceux modifiés à la main, sinon ceux par défaut.
    pub fn models_for(&self, provider_id: &str) -> Models {
        self.provider_models
            .get(provider_id)
            .cloned()
            .or_else(|| providers::get(provider_id).map(|p| p.default_models()))
            .unwrap_or_default()
    }

    /// Remet dans les clous une valeur reçue de l'interface ou lue sur le disque.
    pub fn sanitized(mut self) -> Self {
        let defaults = Settings::default();

        if self.ui_language != "auto" && !i18n::is_supported(&self.ui_language) {
            self.ui_language = defaults.ui_language.clone();
        }
        if !providers::is_supported(&self.provider) {
            self.provider = defaults.provider.clone();
        }
        keep_if_allowed(&mut self.theme, THEMES, &defaults.theme);
        keep_if_allowed(&mut self.accent, ACCENTS, &defaults.accent);
        keep_if_allowed(&mut self.backdrop, BACKDROPS, &defaults.backdrop);
        keep_if_allowed(&mut self.window_style, WINDOW_STYLES, &defaults.window_style);
        keep_if_allowed(&mut self.model_tier, MODEL_TIERS, &defaults.model_tier);
        keep_if_allowed(&mut self.open_tab, OPEN_TABS, &defaults.open_tab);
        keep_if_allowed(&mut self.last_tab, TABS, &defaults.last_tab);
        keep_if_allowed(&mut self.translate_target, TRANSLATE_TARGETS, &defaults.translate_target);
        keep_if_allowed(&mut self.rewrite_mode, REWRITE_MODES, &defaults.rewrite_mode);

        // Modèles par IA : on oublie les IA inconnues et on remplace les identifiants vides.
        // Une IA dont les modèles sont ceux par défaut n'a pas besoin d'être enregistrée.
        self.provider_models = std::mem::take(&mut self.provider_models)
            .into_iter()
            .filter_map(|(id, mut models)| {
                let provider = providers::get(&id)?;
                let fallback = provider.default_models();
                clean_model_id(&mut models.fast, &fallback.fast);
                clean_model_id(&mut models.balanced, &fallback.balanced);
                clean_model_id(&mut models.max, &fallback.max);
                (models != fallback).then_some((id, models))
            })
            .collect();

        self.auto_run_limit = self.auto_run_limit.clamp(MIN_AUTO_RUN_LIMIT, MAX_AUTO_RUN_LIMIT);
        self.double_copy_delay_ms = self.double_copy_delay_ms.clamp(MIN_DOUBLE_COPY_MS, MAX_DOUBLE_COPY_MS);

        if let Some(rules) = &mut self.rules {
            if rules.chars().count() > MAX_RULES_CHARS {
                *rules = rules.chars().take(MAX_RULES_CHARS).collect();
            }
        }
        if self.fallback_shortcut.trim().is_empty() {
            self.fallback_shortcut = defaults.fallback_shortcut;
        }
        clean_version(&mut self.update_dismissed);
        clean_version(&mut self.last_seen_version);
        self
    }
}

/// Adapte un fichier écrit par une version plus ancienne de Plume. Appelée seulement à la lecture du
/// fichier : les réglages envoyés par l'interface portent déjà la version actuelle.
fn migrate(mut settings: Settings) -> Settings {
    if settings.settings_version < 2 {
        // « Masquer quand je clique ailleurs » était coché par défaut : on le décoche une fois.
        settings.hide_on_blur = false;
    }
    settings.settings_version = SETTINGS_VERSION;
    settings
}

pub(crate) fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("settings.json"))
}

/// Lit les réglages. Un fichier absent donne les valeurs par défaut.
/// Un fichier abîmé est mis de côté (`settings.json.bak`) et remplacé par les valeurs par défaut.
pub fn load(app: &AppHandle) -> Settings {
    let Some(path) = settings_path(app) else {
        return Settings::default();
    };
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<Settings>(&text) {
            Ok(settings) => migrate(settings).sanitized(),
            Err(_) => {
                let _ = fs::rename(&path, path.with_extension("json.bak"));
                Settings::default()
            }
        },
        Err(_) => Settings::default(),
    }
}

/// Écrit les réglages d'un coup (fichier temporaire puis renommage), pour ne jamais laisser un fichier à moitié écrit.
pub fn save(app: &AppHandle, settings: &Settings) -> io::Result<()> {
    let path = settings_path(app)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "dossier de config introuvable"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let json = serde_json::to_vec_pretty(settings).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs_par_defaut() {
        let s = Settings::default();
        assert_eq!(s.ui_language, "auto");
        assert_eq!(s.theme, "system");
        assert_eq!(s.accent, "yellow");
        assert_eq!(s.provider, providers::DEFAULT);
        assert!(s.auto_run);
        assert_eq!(s.auto_run_limit, 5_000);
        assert!(!s.hide_on_blur, "décoché par défaut depuis la version 2 des réglages");
        assert_eq!(s.settings_version, SETTINGS_VERSION);
        assert!(s.strip_em_dashes);
        assert_eq!(s.double_copy_delay_ms, 500);
        assert_eq!(s.fallback_shortcut, "Alt+Shift+T");
        assert!(s.show_changes);
        assert_eq!(s.rules, None);
    }

    #[test]
    fn un_fichier_incomplet_garde_les_valeurs_par_defaut() {
        let s: Settings = serde_json::from_str(r#"{ "theme": "dark" }"#).unwrap();
        assert_eq!(s.theme, "dark");
        assert_eq!(s.accent, "yellow");
        assert_eq!(s.provider, providers::DEFAULT);
    }

    #[test]
    fn ctrl_c_c_ouvre_la_traduction_par_defaut() {
        let s = Settings::default();
        assert_eq!(s.open_tab, "translate");
        assert_eq!(s.last_tab, "translate");
        // Un fichier écrit avant ce réglage l'obtient aussi.
        let old: Settings = serde_json::from_str(r#"{ "lastTab": "rewrite" }"#).unwrap();
        assert_eq!(old.open_tab, "translate");
        assert_eq!(old.last_tab, "rewrite");
        for tab in OPEN_TABS {
            let s = Settings { open_tab: (*tab).into(), ..Settings::default() }.sanitized();
            assert_eq!(s.open_tab, *tab);
        }
        let s = Settings { open_tab: "ailleurs".into(), ..Settings::default() }.sanitized();
        assert_eq!(s.open_tab, "translate");
    }

    #[test]
    fn recherche_de_mises_a_jour_activee_par_defaut() {
        assert!(Settings::default().check_updates);
        // Un fichier écrit avant la 1.1.0 l'obtient aussi.
        let old: Settings = serde_json::from_str(r#"{ "settingsVersion": 2, "theme": "dark" }"#).unwrap();
        assert!(migrate(old).sanitized().check_updates);
        // Le choix de l'utilisateur est gardé.
        let off: Settings = serde_json::from_str(r#"{ "settingsVersion": 2, "checkUpdates": false }"#).unwrap();
        assert!(!migrate(off).sanitized().check_updates);
    }

    #[test]
    fn fonds_uni_par_defaut_et_un_inconnu_redevient_uni() {
        assert_eq!(Settings::default().backdrop, "plain");
        assert_eq!(BACKDROPS[0], "plain");
        for backdrop in BACKDROPS {
            let s = Settings { backdrop: (*backdrop).into(), ..Settings::default() }.sanitized();
            assert_eq!(s.backdrop, *backdrop);
        }
        let s = Settings { backdrop: "arc-en-ciel".into(), ..Settings::default() }.sanitized();
        assert_eq!(s.backdrop, "plain");
    }

    #[test]
    fn couleurs_d_accent_le_jaune_d_abord_et_une_inconnue_redevient_jaune() {
        assert_eq!(ACCENTS[0], "yellow");
        for accent in ACCENTS {
            let s = Settings { accent: (*accent).into(), ..Settings::default() }.sanitized();
            assert_eq!(s.accent, *accent);
        }
        let s = Settings { accent: "fuchsia".into(), ..Settings::default() }.sanitized();
        assert_eq!(s.accent, "yellow");
    }

    #[test]
    fn un_fichier_de_la_premiere_version_se_lit_encore() {
        let old = r#"{ "theme": "dark", "models": { "fast": "a", "balanced": "b", "max": "c" } }"#;
        let s: Settings = serde_json::from_str(old).unwrap();
        assert_eq!(s.theme, "dark");
        assert!(s.provider_models.is_empty());
    }

    #[test]
    fn un_ancien_fichier_decoche_masquer_quand_je_clique_ailleurs() {
        let old: Settings = serde_json::from_str(r#"{ "hideOnBlur": true, "theme": "dark" }"#).unwrap();
        assert_eq!(old.settings_version, 0);
        let migrated = migrate(old);
        assert!(!migrated.hide_on_blur);
        assert_eq!(migrated.theme, "dark");
        assert_eq!(migrated.settings_version, SETTINGS_VERSION);
    }

    #[test]
    fn un_fichier_a_jour_garde_le_choix_de_l_utilisateur() {
        let current: Settings = serde_json::from_str(r#"{ "settingsVersion": 2, "hideOnBlur": true }"#).unwrap();
        assert!(migrate(current).hide_on_blur);
    }

    #[test]
    fn chaque_ia_a_ses_modeles_par_defaut() {
        let s = Settings::default();
        assert_eq!(s.models_for("mistral").balanced, "mistral-medium-latest");
        assert_eq!(s.models_for("anthropic").max, "claude-opus-5-5");
    }

    #[test]
    fn les_valeurs_hors_limites_sont_corrigees() {
        let mut provider_models = BTreeMap::new();
        provider_models.insert(
            "openai".to_string(),
            Models { fast: "   ".into(), balanced: " gpt-test ".into(), max: "x".repeat(500) },
        );
        provider_models.insert("inconnue".to_string(), Models::default());
        let s = Settings {
            ui_language: "xx".into(),
            theme: "rose".into(),
            provider: "inconnue".into(),
            double_copy_delay_ms: 50,
            auto_run_limit: 0,
            translate_target: "klingon".into(),
            provider_models,
            ..Settings::default()
        }
        .sanitized();
        let openai_defaults = providers::get("openai").unwrap().default_models();
        assert_eq!(s.ui_language, "auto");
        assert_eq!(s.theme, "system");
        assert_eq!(s.provider, providers::DEFAULT);
        assert_eq!(s.double_copy_delay_ms, MIN_DOUBLE_COPY_MS);
        assert_eq!(s.auto_run_limit, MIN_AUTO_RUN_LIMIT);
        assert_eq!(s.translate_target, "auto");
        assert!(!s.provider_models.contains_key("inconnue"));
        let openai = s.models_for("openai");
        assert_eq!(openai.fast, openai_defaults.fast);
        assert_eq!(openai.balanced, "gpt-test");
        assert_eq!(openai.max, openai_defaults.max);
    }

    #[test]
    fn les_modeles_par_defaut_ne_sont_pas_enregistres() {
        let mut provider_models = BTreeMap::new();
        provider_models.insert("gemini".to_string(), providers::get("gemini").unwrap().default_models());
        let s = Settings { provider_models, ..Settings::default() }.sanitized();
        assert!(s.provider_models.is_empty());
    }

    #[test]
    fn le_delai_max_est_borne() {
        let s = Settings { double_copy_delay_ms: 5_000, ..Settings::default() }.sanitized();
        assert_eq!(s.double_copy_delay_ms, MAX_DOUBLE_COPY_MS);
    }

    #[test]
    fn les_regles_trop_longues_sont_coupees() {
        let s = Settings { rules: Some("a".repeat(MAX_RULES_CHARS + 10)), ..Settings::default() }.sanitized();
        assert_eq!(s.rules.unwrap().chars().count(), MAX_RULES_CHARS);
    }

    #[test]
    fn seuls_des_numeros_de_version_sont_gardes() {
        let s = Settings { update_dismissed: "1.3.0".into(), last_seen_version: "1.2.0".into(), ..Settings::default() }.sanitized();
        assert_eq!((s.update_dismissed.as_str(), s.last_seen_version.as_str()), ("1.3.0", "1.2.0"));
        let s = Settings { update_dismissed: "<b>1.3</b>".into(), last_seen_version: "9".repeat(30), ..Settings::default() }.sanitized();
        assert_eq!((s.update_dismissed.as_str(), s.last_seen_version.as_str()), ("", ""));
    }

    #[test]
    fn un_vieux_fichier_sans_version_vue_montre_quoi_de_neuf() {
        // Réglages écrits avant la 1.2.0 : pas de version vue, donc « Quoi de neuf » s'affichera.
        let s: Settings = serde_json::from_str(r#"{ "onboardingDone": true, "checkUpdates": true }"#).unwrap();
        assert!(s.onboarding_done && s.last_seen_version.is_empty() && s.update_dismissed.is_empty());
    }

    #[test]
    fn le_json_ne_contient_aucun_champ_de_cle() {
        let json = serde_json::to_string(&Settings::default()).unwrap().to_lowercase();
        assert!(!json.contains("apikey") && !json.contains("api_key") && !json.contains("secret"));
    }
}
