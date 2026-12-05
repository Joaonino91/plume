//! Les clés API dans le coffre-fort du système (le Gestionnaire d'identification sous Windows,
//! le Keystore sur Android).
//! Une clé par IA, pour pouvoir changer d'IA sans tout ressaisir.
//!
//! Les clés ne sortent jamais de ce module vers l'interface : seuls « une clé est enregistrée »
//! et ses 4 derniers caractères en sortent. Elles ne sont jamais écrites dans un fichier ni dans un log.

use std::collections::BTreeMap;

// Android : la même API, par keyring-core et le Keystore (choisi au démarrage dans android.rs).
#[cfg(target_os = "android")]
use keyring_core as keyring;
use keyring::Entry;
use serde::Serialize;

use crate::{error::ErrorCode, providers};

const SERVICE: &str = "Plume";
/// Une clé API fait au plus quelques centaines de caractères. Au-delà, ce n'est pas une clé.
const MAX_KEY_LEN: usize = 512;

/// Ce que l'interface a le droit de savoir sur la clé de l'IA choisie.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub saved: bool,
    pub last4: Option<String>,
}

fn account(provider: &str) -> String {
    format!("{provider}-api-key")
}

fn entry(provider: &str) -> keyring::Result<Entry> {
    #[cfg(windows)]
    {
        // Nom affiché dans le Gestionnaire d'identification de Windows.
        let target = format!("Plume ({provider} API key)");
        Entry::new_with_target(&target, SERVICE, &account(provider))
    }
    #[cfg(not(windows))]
    {
        Entry::new(SERVICE, &account(provider))
    }
}

/// Lit la clé d'une IA. Réservé au cœur Rust (appels aux API).
pub fn load(provider: &str) -> Option<String> {
    let key = entry(provider).ok()?.get_password().ok()?;
    (!key.is_empty()).then_some(key)
}

pub fn save(provider: &str, key: &str) -> keyring::Result<()> {
    entry(provider)?.set_password(key)
}

pub fn delete(provider: &str) -> keyring::Result<()> {
    match entry(provider)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(err) => Err(err),
    }
}

/// Les 4 derniers caractères de chaque clé enregistrée, par IA.
pub fn saved_keys() -> BTreeMap<String, String> {
    providers::PROVIDERS
        .iter()
        .filter_map(|p| load(p.id).map(|key| (p.id.to_string(), last4(&key))))
        .collect()
}

/// Les 4 derniers caractères, seule partie d'une clé jamais affichée.
pub fn last4(key: &str) -> String {
    let chars: Vec<char> = key.chars().collect();
    chars[chars.len().saturating_sub(4)..].iter().collect()
}

/// Vérifie la forme d'une clé saisie avant de l'envoyer à l'IA.
pub fn normalize(input: &str) -> Result<String, ErrorCode> {
    let key = input.trim();
    if key.is_empty() {
        return Err(ErrorCode::EmptyKey);
    }
    if key.len() > MAX_KEY_LEN || !key.is_ascii() || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(ErrorCode::InvalidKey);
    }
    Ok(key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seuls_les_4_derniers_caracteres_sortent() {
        assert_eq!(last4("sk-ant-test-abcd1234"), "1234");
        assert_eq!(last4("ab"), "ab");
    }

    #[test]
    fn une_cle_par_ia() {
        assert_eq!(account("openai"), "openai-api-key");
        assert_ne!(account("openai"), account("gemini"));
    }

    #[test]
    fn une_cle_vide_est_refusee() {
        assert_eq!(normalize("   "), Err(ErrorCode::EmptyKey));
    }

    #[test]
    fn les_espaces_autour_sont_retires() {
        assert_eq!(normalize("  sk-ant-abc  \n").unwrap(), "sk-ant-abc");
    }

    #[test]
    fn une_cle_de_forme_impossible_est_refusee() {
        assert_eq!(normalize("sk ant"), Err(ErrorCode::InvalidKey));
        assert_eq!(normalize("clé-é"), Err(ErrorCode::InvalidKey));
        assert_eq!(normalize(&"a".repeat(MAX_KEY_LEN + 1)), Err(ErrorCode::InvalidKey));
    }

    #[test]
    fn le_statut_serialise_ne_contient_pas_la_cle() {
        let key = "sk-ant-secret-0000-wxyz";
        let status = KeyStatus { saved: true, last4: Some(last4(key)) };
        let json = serde_json::to_string(&status).unwrap();
        assert!(!json.contains("secret"));
        assert!(json.contains("wxyz"));
    }
}
