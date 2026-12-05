//! Textes affichés par le Rust (menu et infobulle de la zone de notification).
//! Ils viennent des mêmes fichiers de traduction que l'interface (`src/i18n/*.json`),
//! embarqués dans l'exe par build.rs.

use std::{collections::HashMap, sync::OnceLock};

// Généré par build.rs : `LANGUAGES = [(code, contenu du fichier JSON), …]`.
include!(concat!(env!("OUT_DIR"), "/i18n_files.rs"));

/// Langue de référence : toute clé manquante ailleurs est prise ici.
pub const REFERENCE: &str = "fr";
/// Langue utilisée quand celle de Windows n'est pas disponible.
pub const FALLBACK: &str = "en";

type Table = HashMap<String, String>;

fn tables() -> &'static HashMap<&'static str, Table> {
    static TABLES: OnceLock<HashMap<&'static str, Table>> = OnceLock::new();
    TABLES.get_or_init(|| {
        LANGUAGES
            .iter()
            .map(|(code, json)| (*code, serde_json::from_str(json).unwrap_or_default()))
            .collect()
    })
}

pub fn is_supported(code: &str) -> bool {
    LANGUAGES.iter().any(|(c, _)| *c == code)
}

/// Résout le réglage de langue : « auto » suit la langue d'affichage de Windows,
/// avec l'anglais si elle n'est pas disponible.
pub fn resolve(setting: &str) -> String {
    resolve_with(setting, sys_locale::get_locale().as_deref())
}

pub fn resolve_with(setting: &str, system_locale: Option<&str>) -> String {
    if is_supported(setting) {
        return setting.to_string();
    }
    system_locale
        .and_then(|tag| tag.split(['-', '_']).next())
        .map(str::to_ascii_lowercase)
        .filter(|code| is_supported(code))
        .unwrap_or_else(|| FALLBACK.to_string())
}

/// Texte traduit pour une clé. `{shortcut}` est remplacé par le raccourci dans la même langue.
pub fn t(lang: &str, key: &str) -> String {
    let raw = lookup(lang, key);
    if raw.contains("{shortcut}") {
        raw.replace("{shortcut}", &lookup(lang, "shortcut.trigger"))
    } else {
        raw
    }
}

fn lookup(lang: &str, key: &str) -> String {
    let tables = tables();
    // Sur Mac, une clé en `.mac` remplace celle de Windows (⌘ + C + C au lieu de Ctrl + C + C).
    #[cfg(target_os = "macos")]
    {
        let mac_key = format!("{key}.mac");
        if let Some(text) = [lang, REFERENCE].iter().find_map(|code| tables.get(*code)?.get(&mac_key)) {
            return text.clone();
        }
    }
    [lang, REFERENCE]
        .iter()
        .find_map(|code| tables.get(*code)?.get(key))
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_cinq_langues_sont_la() {
        for code in ["fr", "en", "es", "de", "it"] {
            assert!(is_supported(code), "langue manquante : {code}");
        }
    }

    #[test]
    fn automatique_suit_windows() {
        assert_eq!(resolve_with("auto", Some("fr-FR")), "fr");
        assert_eq!(resolve_with("auto", Some("de_CH")), "de");
        assert_eq!(resolve_with("auto", Some("IT")), "it");
    }

    #[test]
    fn langue_windows_indisponible_donne_l_anglais() {
        assert_eq!(resolve_with("auto", Some("pt-BR")), "en");
        assert_eq!(resolve_with("auto", None), "en");
    }

    #[test]
    fn un_choix_explicite_gagne() {
        assert_eq!(resolve_with("es", Some("fr-FR")), "es");
    }

    #[test]
    fn toutes_les_langues_ont_les_textes_du_rust() {
        let keys = [
            "shortcut.trigger",
            "tray.open",
            "tray.pause",
            "tray.settings",
            "tray.quit",
            "tray.tooltipActive",
            "tray.tooltipPaused",
            "tray.update",
        ];
        for (code, _) in LANGUAGES {
            for key in keys {
                assert!(tables()[*code].contains_key(key), "{code} : clé {key} manquante");
            }
        }
    }

    #[test]
    fn le_raccourci_suit_la_langue() {
        if cfg!(target_os = "macos") {
            // Sur Mac, les clés en `.mac` passent devant : ⌘ + C + C dans toutes les langues.
            assert_eq!(t("fr", "tray.tooltipActive"), "Plume : ⌘ + C + C actif");
            assert!(t("de", "tray.tooltipActive").contains("⌘ + C + C"));
        } else {
            assert_eq!(t("fr", "tray.tooltipActive"), "Plume : Ctrl + C + C actif");
            assert!(t("de", "tray.tooltipActive").contains("Strg + C + C"));
        }
    }

    #[test]
    fn toutes_les_langues_ont_les_memes_cles() {
        let reference: Vec<_> = {
            let mut keys: Vec<_> = tables()[REFERENCE].keys().collect();
            keys.sort();
            keys
        };
        for (code, _) in LANGUAGES {
            let mut keys: Vec<_> = tables()[*code].keys().collect();
            keys.sort();
            assert_eq!(keys, reference, "{code} n'a pas les mêmes clés que {REFERENCE}");
        }
    }
}
